# Записи 137001–138000

[По модулям](README.md) · [Предыдущий том](symbols-0137.md) · [Следующий том](symbols-0139.md)

<a id="sym-137001"></a>

## FAnimationSetupCustomization::CustomizeChildren

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 381 · function

```
void FAnimationSetupCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 381–411

```
383 Объявляет — uint32 NumChildren;
384 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
385 Объявляет — const FName AnimSequencePropertyName = GET_MEMBER_NAME_CHECKED(FAnimationSetup, AnimSequence);
386 Записывает в AnimSequencePropertyHandle значение StructPropertyHandle->GetChildHandle(AnimSequencePropertyName)
388 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
390   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
391   Объявляет — IDetailPropertyRow& Property = StructBuilder.AddProperty(ChildHandle);
394   Если (AnimSequencePropertyHandle.IsValid() && (ChildHandle->GetProperty()->GetFName() != AnimSequencePropertyName))
396     Вызывает Property.IsEnabled(TAttribute<bool>::Create([this]() -> bool { if ( AnimSequencePropertyHandle.Get()) { UObject* ObjectPtr = nullptr; if (AnimSequencePropertyHandle->GetValue(ObjectPtr) == FPropertyAccess::Success) { return ObjectPtr != nullptr; } } return false; }))
```

<a id="sym-137002"></a>

## FAnimationSetupCustomization::CustomizeChildren::__anon28fa4aa30802

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Private/SetupDetailsViewCustomizations.cpp, строка 397 · function

```
bool FAnimationSetupCustomization::CustomizeChildren::__anon28fa4aa30802()
```

Лямбда AST · строки 397–408

```
396 Захват лямбды — [this]
398 Если ( AnimSequencePropertyHandle.Get())
400   Объявляет — UObject* ObjectPtr = nullptr;
401   Если (AnimSequencePropertyHandle->GetValue(ObjectPtr) == FPropertyAccess::Success)
403     Возвращает ObjectPtr != nullptr
407 Возвращает false
```

<a id="sym-137003"></a>

## FAnimSharingEdModule::FAnimSharingEdModule

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/AnimationSharingEdModule.h, строка 13 · function

```
FAnimSharingEdModule::FAnimSharingEdModule()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-137004"></a>

## FAnimSharingEdModule::StartupModule

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/AnimationSharingEdModule.h, строка 15 · prototype

```
void FAnimSharingEdModule::StartupModule()
```

[Разбор связанной реализации](symbols-0137.md#sym-136973)

<a id="sym-137005"></a>

## FAnimSharingEdModule::ShutdownModule

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/AnimationSharingEdModule.h, строка 16 · prototype

```
void FAnimSharingEdModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0137.md#sym-136974)

<a id="sym-137006"></a>

## UAnimationSharingSetupFactory::FactoryCreateNew

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/AnimationSharingSetupFactory.h, строка 17 · prototype

```
UObject * UAnimationSharingSetupFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0137.md#sym-136976)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-137007"></a>

## UAnimationSharingSetupFactory::GetMenuCategories

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/AnimationSharingSetupFactory.h, строка 18 · prototype

```
uint32 UAnimationSharingSetupFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136977)

<a id="sym-137008"></a>

## FAssetTypeActions_AnimationSharingSetup::GetName

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/AssetTypeActions_AnimationSharingSetup.h, строка 12 · function

```
FText FAssetTypeActions_AnimationSharingSetup::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AnimationSharingSetup", "Animation Sharing Setup". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AnimationSharingSetup", "Animation Sharing Setup")
```

<a id="sym-137009"></a>

## FAssetTypeActions_AnimationSharingSetup::GetTypeColor

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/AssetTypeActions_AnimationSharingSetup.h, строка 13 · function

```
FColor FAssetTypeActions_AnimationSharingSetup::GetTypeColor() const
```

Возвращает результат FColor с аргументами 255, 10, 255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает FColor(255, 10, 255)
```

<a id="sym-137010"></a>

## FAssetTypeActions_AnimationSharingSetup::GetSupportedClass

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/AssetTypeActions_AnimationSharingSetup.h, строка 14 · function

```
UClass * FAssetTypeActions_AnimationSharingSetup::GetSupportedClass() const
```

Возвращает результат UAnimationSharingSetup::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает UAnimationSharingSetup::StaticClass()
```

<a id="sym-137011"></a>

## FAssetTypeActions_AnimationSharingSetup::GetCategories

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/AssetTypeActions_AnimationSharingSetup.h, строка 15 · function

```
uint32 FAssetTypeActions_AnimationSharingSetup::GetCategories()
```

AST · строки 15–15

```
15 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-137012"></a>

## FAssetTypeActions_AnimationSharingSetup::GetSubMenus

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/AssetTypeActions_AnimationSharingSetup.h, строка 16 · function

```
const TArray<FText> & FAssetTypeActions_AnimationSharingSetup::GetSubMenus() const
```

Границы Ctags · строки 16–23

```
18 Объявляет — static const TArray<FText> SubMenus { NSLOCTEXT("AssetTypeActions", "AnimAdvancedSubMenu", "Advanced") };
22 Возвращает SubMenus
```

<a id="sym-137013"></a>

## GetStateEnumClass

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 9 · prototype

```
UEnum * GetStateEnumClass(const TSharedPtr<IPropertyHandle> & InProperty)
```

[Разбор связанной реализации](symbols-0137.md#sym-136997)

<a id="sym-137014"></a>

## FPerSkeletonAnimationSharingSetupCustomization::MakeInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 14 · prototype

```
TSharedRef<IPropertyTypeCustomization> FPerSkeletonAnimationSharingSetupCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0137.md#sym-136978)

<a id="sym-137015"></a>

## FPerSkeletonAnimationSharingSetupCustomization::FPerSkeletonAnimationSharingSetupCustomization

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 16 · function

```
FPerSkeletonAnimationSharingSetupCustomization::FPerSkeletonAnimationSharingSetupCustomization()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-137016"></a>

## FPerSkeletonAnimationSharingSetupCustomization::~FPerSkeletonAnimationSharingSetupCustomization

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 17 · prototype

```
FPerSkeletonAnimationSharingSetupCustomization::~FPerSkeletonAnimationSharingSetupCustomization()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-137017"></a>

## FPerSkeletonAnimationSharingSetupCustomization::CustomizeHeader

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 20 · prototype

```
void FPerSkeletonAnimationSharingSetupCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0137.md#sym-136979)

Комментарий исходника

```
Begin IPropertyTypeCustomization interface
```

<a id="sym-137018"></a>

## FPerSkeletonAnimationSharingSetupCustomization::CustomizeChildren

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 21 · prototype

```
void FPerSkeletonAnimationSharingSetupCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0137.md#sym-136980)

<a id="sym-137019"></a>

## FPerSkeletonAnimationSharingSetupCustomization::GetSkeletonName

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 25 · prototype

```
FText FPerSkeletonAnimationSharingSetupCustomization::GetSkeletonName() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136985)

<a id="sym-137020"></a>

## FAnimationStateEntryCustomization::MakeInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 33 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAnimationStateEntryCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0137.md#sym-136986)

<a id="sym-137021"></a>

## FAnimationStateEntryCustomization::FAnimationStateEntryCustomization

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 35 · function

```
FAnimationStateEntryCustomization::FAnimationStateEntryCustomization()
```

AST · строки 35–35

```
35 Инициализирует — : StatePropertyHandle(nullptr), ProcessorPropertyHandle(nullptr), CachedComboBoxEnumClass(nullptr)
35 Пустое тело функции.
```

<a id="sym-137022"></a>

## FAnimationStateEntryCustomization::~FAnimationStateEntryCustomization

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 36 · prototype

```
FAnimationStateEntryCustomization::~FAnimationStateEntryCustomization()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-137023"></a>

## FAnimationStateEntryCustomization::CustomizeHeader

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 39 · prototype

```
void FAnimationStateEntryCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0137.md#sym-136987)

Комментарий исходника

```
Begin IPropertyTypeCustomization interface
```

<a id="sym-137024"></a>

## FAnimationStateEntryCustomization::CustomizeChildren

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 40 · prototype

```
void FAnimationStateEntryCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0137.md#sym-136988)

<a id="sym-137025"></a>

## FAnimationStateEntryCustomization::GetStateName

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 44 · prototype

```
FText FAnimationStateEntryCustomization::GetStateName(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136990)

<a id="sym-137026"></a>

## FAnimationStateEntryCustomization::CreateEnumSelectionWidget

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 45 · prototype

```
FDetailWidgetRow & FAnimationStateEntryCustomization::CreateEnumSelectionWidget(TSharedRef<IPropertyHandle> ChildHandle,IDetailChildrenBuilder & StructBuilder)
```

[Разбор связанной реализации](symbols-0137.md#sym-136991)

<a id="sym-137027"></a>

## FAnimationStateEntryCustomization::GetComboBoxSourceItems

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 46 · prototype

```
const TArray<TSharedPtr<FString>> FAnimationStateEntryCustomization::GetComboBoxSourceItems() const
```

[Разбор связанной реализации](symbols-0137.md#sym-136992)

<a id="sym-137028"></a>

## FAnimationStateEntryCustomization::GetSelectedEnum

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 47 · prototype

```
const TSharedPtr<FString> FAnimationStateEntryCustomization::GetSelectedEnum(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0137.md#sym-136993)

<a id="sym-137029"></a>

## FAnimationStateEntryCustomization::SelectedEnumChanged

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 48 · prototype

```
void FAnimationStateEntryCustomization::SelectedEnumChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0137.md#sym-136995)

<a id="sym-137030"></a>

## FAnimationStateEntryCustomization::GenerateEnumComboBoxItems

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 49 · prototype

```
void FAnimationStateEntryCustomization::GenerateEnumComboBoxItems()
```

[Разбор связанной реализации](symbols-0137.md#sym-136996)

<a id="sym-137031"></a>

## FAnimationSetupCustomization::MakeInstance

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 62 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAnimationSetupCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0137.md#sym-136998)

<a id="sym-137032"></a>

## FAnimationSetupCustomization::FAnimationSetupCustomization

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 64 · function

```
FAnimationSetupCustomization::FAnimationSetupCustomization()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-137033"></a>

## FAnimationSetupCustomization::~FAnimationSetupCustomization

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 65 · prototype

```
FAnimationSetupCustomization::~FAnimationSetupCustomization()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-137034"></a>

## FAnimationSetupCustomization::CustomizeHeader

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 68 · prototype

```
void FAnimationSetupCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0137.md#sym-136999)

Комментарий исходника

```
Begin IPropertyTypeCustomization interface
```

<a id="sym-137035"></a>

## FAnimationSetupCustomization::CustomizeChildren

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 69 · prototype

```
void FAnimationSetupCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0138.md#sym-137001)

<a id="sym-137036"></a>

## FAnimationSetupCustomization::GetAnimationName

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/Public/SetupDetailsViewCustomizations.h, строка 73 · prototype

```
FText FAnimationSetupCustomization::GetAnimationName(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

Реализация для этой записи пока не установлена.

<a id="sym-137037"></a>

## FBlankPlugin::StartupModule

Plugins/Developer/BlankPlugin/Source/BlankPlugin/Private/BlankPlugin.cpp, строка 9 · prototype

```
void FBlankPlugin::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-137038"></a>

## FBlankPlugin::ShutdownModule

Plugins/Developer/BlankPlugin/Source/BlankPlugin/Private/BlankPlugin.cpp, строка 10 · prototype

```
void FBlankPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0138.md#sym-137040)

<a id="sym-137039"></a>

## IMPLEMENT_MODULE

Plugins/Developer/BlankPlugin/Source/BlankPlugin/Private/BlankPlugin.cpp, строка 13 · function

```
IMPLEMENT_MODULE(FBlankPlugin,BlankPlugin)
```

Границы Ctags · строки 13–20

```
18 Пустое тело функции.
```

<a id="sym-137040"></a>

## FBlankPlugin::ShutdownModule

Plugins/Developer/BlankPlugin/Source/BlankPlugin/Private/BlankPlugin.cpp, строка 23 · function

```
void FBlankPlugin::ShutdownModule()
```

AST · строки 23–27

```
24 Пустое тело функции.
```

<a id="sym-137041"></a>

## IBlankPlugin::Get

Plugins/Developer/BlankPlugin/Source/BlankPlugin/Public/IBlankPlugin.h, строка 25 · function

```
IBlankPlugin & IBlankPlugin::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked< IBlankPlugin >( "BlankPlugin" )
```

<a id="sym-137042"></a>

## IBlankPlugin::IsAvailable

Plugins/Developer/BlankPlugin/Source/BlankPlugin/Public/IBlankPlugin.h, строка 35 · function

```
bool IBlankPlugin::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "BlankPlugin" )
```

<a id="sym-137043"></a>

## LLM_DEFINE_TAG

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessModule.cpp, строка 10 · prototype

```
LLM_DEFINE_TAG(CLionSourceCodeAccess)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-137044"></a>

## IMPLEMENT_MODULE

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessModule.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(FCLionSourceCodeAccessModule,CLionSourceCodeAccess)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-137045"></a>

## FCLionSourceCodeAccessModule::ShutdownModule

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessModule.cpp, строка 14 · function

```
void FCLionSourceCodeAccessModule::ShutdownModule()
```

AST · строки 14–18

```
17 Вызывает IModularFeatures::Get().UnregisterModularFeature(TEXT("SourceCodeAccessor"), &CLionSourceCodeAccessor)
```

<a id="sym-137046"></a>

## FCLionSourceCodeAccessModule::StartupModule

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessModule.cpp, строка 20 · function

```
void FCLionSourceCodeAccessModule::StartupModule()
```

AST · строки 20–29

```
22 Вызывает LLM_SCOPE_BYTAG(CLionSourceCodeAccess)
25 Вызывает CLionSourceCodeAccessor.RefreshAvailability()
28 Вызывает IModularFeatures::Get().RegisterModularFeature(TEXT("SourceCodeAccessor"), &CLionSourceCodeAccessor)
```

<a id="sym-137047"></a>

## FCLionSourceCodeAccessModule::SupportsDynamicReloading

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessModule.cpp, строка 31 · function

```
bool FCLionSourceCodeAccessModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-137048"></a>

## FCLionSourceCodeAccessModule::GetAccessor

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessModule.cpp, строка 36 · function

```
FCLionSourceCodeAccessor & FCLionSourceCodeAccessModule::GetAccessor()
```

Границы Ctags · строки 36–39

```
38 Возвращает CLionSourceCodeAccessor
```

<a id="sym-137049"></a>

## FCLionSourceCodeAccessModule::StartupModule

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessModule.h, строка 12 · prototype

```
void FCLionSourceCodeAccessModule::StartupModule()
```

[Разбор связанной реализации](symbols-0138.md#sym-137046)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-137050"></a>

## FCLionSourceCodeAccessModule::ShutdownModule

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessModule.h, строка 14 · prototype

```
void FCLionSourceCodeAccessModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0138.md#sym-137045)

<a id="sym-137051"></a>

## FCLionSourceCodeAccessModule::SupportsDynamicReloading

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessModule.h, строка 16 · prototype

```
bool FCLionSourceCodeAccessModule::SupportsDynamicReloading()
```

[Разбор связанной реализации](symbols-0138.md#sym-137047)

<a id="sym-137052"></a>

## FCLionSourceCodeAccessModule::GetAccessor

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessModule.h, строка 18 · prototype

```
FCLionSourceCodeAccessor & FCLionSourceCodeAccessModule::GetAccessor()
```

[Разбор связанной реализации](symbols-0138.md#sym-137048)

<a id="sym-137053"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCLionAccessor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-137054"></a>

## FCLionSourceCodeAccessor::RefreshAvailability

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.cpp, строка 24 · function

```
void FCLionSourceCodeAccessor::RefreshAvailability()
```

AST · строки 24–38

```
27 Записывает в ExecutablePath значение FindExecutablePath()
30 Если (!ExecutablePath.IsEmpty())
32   Записывает в bHasCLionInstalled значение true
34 Иначе
36   Записывает в bHasCLionInstalled значение false
```

<a id="sym-137055"></a>

## FCLionSourceCodeAccessor::AddSourceFiles

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.cpp, строка 40 · function

```
bool FCLionSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–44

```
43 Возвращает false
```

<a id="sym-137056"></a>

## FCLionSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.cpp, строка 46 · function

```
bool FCLionSourceCodeAccessor::CanAccessSourceCode() const
```

AST · строки 46–49

```
48 Возвращает bHasCLionInstalled
```

<a id="sym-137057"></a>

## FCLionSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.cpp, строка 51 · function

```
bool FCLionSourceCodeAccessor::DoesSolutionExist() const
```

AST · строки 51–65

```
53 Объявляет — FString Path = FPaths::Combine(*FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()), TEXT("CMakeLists.txt"));
54 Если (FPaths::FileExists(Path))
56   Возвращает true
59 Записывает в Path значение FPaths::Combine(*FPaths::ConvertRelativePathToFull(FPaths::RootDir()), TEXT("CMakeLists.txt"))
60 Если (FPaths::FileExists(Path))
62   Возвращает true
64 Возвращает false
```

<a id="sym-137058"></a>

## FCLionSourceCodeAccessor::GetDescriptionText

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.cpp, строка 67 · function

```
FText FCLionSourceCodeAccessor::GetDescriptionText() const
```

Возвращает результат LOCTEXT с аргументами "CLionDisplayDesc", "Open source code files in CLion". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает LOCTEXT("CLionDisplayDesc", "Open source code files in CLion")
```

<a id="sym-137059"></a>

## FCLionSourceCodeAccessor::GetFName

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.cpp, строка 72 · function

```
FName FCLionSourceCodeAccessor::GetFName() const
```

Возвращает результат FName с аргументами "CLionSourceCodeAccessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает FName("CLionSourceCodeAccessor")
```

<a id="sym-137060"></a>

## FCLionSourceCodeAccessor::GetNameText

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.cpp, строка 77 · function

```
FText FCLionSourceCodeAccessor::GetNameText() const
```

Возвращает результат LOCTEXT с аргументами "CLionDisplayName", "CLion". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает LOCTEXT("CLionDisplayName", "CLion")
```

<a id="sym-137061"></a>

## FCLionSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.cpp, строка 82 · function

```
bool FCLionSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber)
```

AST · строки 82–100

```
84 Если (!bHasCLionInstalled)
86   Возвращает false
89 Объявляет — const FString Path = FString::Printf(TEXT("\"%s\" --line %d \"%s\""), *FPaths::ConvertRelativePathToFull(*FPaths::ProjectDir()), LineNumber, *FullPath);
91 Объявляет — FProcHandle Proc = FPlatformProcess::CreateProc(*ExecutablePath, *Path, true, true, false, nullptr, 0, nullptr, nullptr);
92 Если (!Proc.IsValid())
94   Вызывает UE_LOGF(LogCLionAccessor, Warning, "Opening file (%ls) at a specific line failed.", *Path)
95   Вызывает FPlatformProcess::CloseProc(Proc)
96   Возвращает false
99 Возвращает true
```

<a id="sym-137062"></a>

## FCLionSourceCodeAccessor::OpenSolution

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.cpp, строка 102 · function

```
bool FCLionSourceCodeAccessor::OpenSolution()
```

AST · строки 102–114

```
104 Если (!bHasCLionInstalled)
106   Возвращает false
109 Объявляет — const FString Path = FString::Printf(TEXT("\"%s\""), *FPaths::ConvertRelativePathToFull(*FPaths::ProjectDir()));
111 Вызывает FPlatformProcess::CreateProc(*ExecutablePath, *Path, true, true, false, nullptr, 0, nullptr, nullptr)
113 Возвращает true
```

<a id="sym-137063"></a>

## FCLionSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.cpp, строка 116 · function

```
bool FCLionSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

AST · строки 116–138

```
118 Если (!bHasCLionInstalled)
120   Возвращает false
123 Объявляет — FString CorrectSolutionPath = InSolutionPath;
124 Если (InSolutionPath.EndsWith(TEXT("UE5")))
126   Вызывает CorrectSolutionPath.LeftInline(CorrectSolutionPath.Len() - 3)
129 Объявляет — int32 LastPathIndex = CorrectSolutionPath.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromEnd);
130 Если (LastPathIndex > -1)
132   Вызывает CorrectSolutionPath.LeftInline(LastPathIndex + 1)
135 Записывает в CorrectSolutionPath значение FString::Printf(TEXT("\"%sCMakeLists.txt\""), *CorrectSolutionPath)
137 Возвращает FPlatformProcess::CreateProc(*ExecutablePath, *CorrectSolutionPath, true, true, false, nullptr, 0, nullptr, nullptr).IsValid()
```

<a id="sym-137064"></a>

## FCLionSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.cpp, строка 140 · function

```
bool FCLionSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

AST · строки 140–168

```
142 Если (!bHasCLionInstalled)
144   Возвращает false
147 Объявляет — FString SourceFilesList = "";
150 Перебор — for (const auto& SourcePath : AbsoluteSourcePaths)
152   Записывает в SourceFilesList значение FString::Printf(TEXT("%s \"%s\""), *SourceFilesList, *SourcePath)
156 Вызывает SourceFilesList.TrimStartInline()
157 Вызывает SourceFilesList.TrimEndInline()
159 Объявляет — FProcHandle Proc = FPlatformProcess::CreateProc(*ExecutablePath, *SourceFilesList, true, false, false, nullptr, 0, nullptr, nullptr);
160 Если (!Proc.IsValid())
162   Вызывает UE_LOGF(LogCLionAccessor, Warning, "Opening the source file (%ls) failed.", *SourceFilesList)
163   Вызывает FPlatformProcess::CloseProc(Proc)
164   Возвращает false
167 Возвращает true
```

<a id="sym-137065"></a>

## FCLionSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.cpp, строка 170 · function

```
bool FCLionSourceCodeAccessor::SaveAllOpenDocuments() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 170–183

```
182 Возвращает false
```

<a id="sym-137066"></a>

## GetExecPathFromDesktopFile

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.cpp, строка 188 · function

```
bool GetExecPathFromDesktopFile(const FString & DesktopFilePath,FString & OutExecPath)
```

AST · строки 188–205

```
190 Если (!FPaths::FileExists(DesktopFilePath))
192   Возвращает false
195 Объявляет — FString DesktopFileContents;
196 Вызывает FFileHelper::LoadFileToString(DesktopFileContents, *DesktopFilePath)
198 Объявляет — const bool Result = FParse::Value(*DesktopFileContents, TEXT("Exec="), OutExecPath);
199 Если (!FPaths::FileExists(OutExecPath))
201   Возвращает false
204 Возвращает Result
```

<a id="sym-137067"></a>

## FCLionSourceCodeAccessor::FindExecutablePath

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.cpp, строка 209 · function

```
FString FCLionSourceCodeAccessor::FindExecutablePath()
```

AST с фрагментами · строки 209–343

```
211 Ветка препроцессора — #if PLATFORM_WINDOWS
213   Объявляет — FString ToolboxBinPath;
215   Если (FWindowsPlatformMisc::QueryRegKey(HKEY_CURRENT_USER, TEXT("Software\\JetBrains\\Toolbox\\"), TEXT(""), ToolboxBinPath))
217     Вызывает FPaths::NormalizeDirectoryName(ToolboxBinPath)
218     Объявляет — FString PatternString(TEXT("(.*)/bin"));
219     Объявляет — FRegexPattern Pattern(PatternString);
220     Объявляет — FRegexMatcher Matcher(Pattern, ToolboxBinPath);
221     Если (Matcher.FindNext())
223       Объявляет — FString ToolboxPath = Matcher.GetCaptureGroup(1);
225       Объявляет — FString SettingJsonPath = FPaths::Combine(ToolboxPath, FString(".settings.json"));
226       Если (FPaths::FileExists(SettingJsonPath))
228         Объявляет — FString JsonStr;
229         Вызывает FFileHelper::LoadFileToString(JsonStr, *SettingJsonPath)
230         Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(JsonStr);
231         Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject());
232         Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
234           Объявляет — FString InstallLocation;
235           Если (JsonObject->TryGetStringField(TEXT("install_location"), InstallLocation))
237             Если (!InstallLocation.IsEmpty())
239               Записывает в ToolboxPath значение InstallLocation
245       Объявляет — FString CLionHome = FPaths::Combine(ToolboxPath, FString("apps"), FString("CLion"));
246       Если (FPaths::DirectoryExists(CLionHome))
248         Объявляет — TArray<FString> IDEPaths;
249         Вызывает IFileManager::Get().FindFilesRecursive(IDEPaths, *CLionHome, TEXT("clion64.exe"), true, false)
250         Если (IDEPaths.Num() > 0)
252           Возвращает IDEPaths[0]
259   Объявляет — FString OpenCommand;
260   Если (!FWindowsPlatformMisc::QueryRegKey(HKEY_CURRENT_USER, TEXT("SOFTWARE\\Classes\\Applications\\clion64.exe\\shell\\open\\command\\"), TEXT(""), OpenCommand))
262     Вызывает FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Classes\\Applications\\clion64.exe\\shell\\open\\command\\"), TEXT(""), OpenCommand)
265   Объявляет — FString PatternString(TEXT("\"(.*)\" \".*\""));
266   Объявляет — FRegexPattern Pattern(PatternString);
267   Объявляет — FRegexMatcher Matcher(Pattern, OpenCommand);
268   Если (Matcher.FindNext())
270     Объявляет — FString IDEPath = Matcher.GetCaptureGroup(1);
271     Если (FPaths::FileExists(IDEPath))
273       Возвращает IDEPath
277   Ветка препроцессора — #elif PLATFORM_MAC
280     Объявляет — NSURL* CLionPreviewURL = [[NSWorkspace sharedWorkspace] URLForApplicationWithBundleIdentifier:@"com.jetbrains.CLion-EAP"]; if (CLionPreviewURL != nullptr)
283     Возвращает FString([CLionPreviewURL path])
287     Объявляет — NSURL* CLionURL = [[NSWorkspace sharedWorkspace] URLForApplicationWithBundleIdentifier:@"com.jetbrains.CLion"];
288     Если (CLionURL != nullptr)
290       Возвращает FString([CLionURL path])
294     Если (FPaths::FileExists(TEXT("/Applications/CLion.app/Contents/MacOS/clion")))
296       Возвращает TEXT("/Applications/CLion.app/Contents/MacOS/clion")
299     Ветка препроцессора — #else
302       Если (FPaths::FileExists(TEXT("/opt/clion/bin/clion.sh")))
304         Возвращает TEXT("/opt/clion/bin/clion.sh")
307       Объявляет — FString ClionPath;
310       Объявляет — FString DesktopFilePath = TEXT("/usr/share/applications/jetbrains-clion.desktop");
311       Если (GetExecPathFromDesktopFile(DesktopFilePath, ClionPath))
313         Возвращает ClionPath
317       Записывает в DesktopFilePath значение FPaths::Combine(FPlatformMisc::GetEnvironmentVariable(TEXT("HOME")), TEXT("/.local/share/applications/jetbrains-clion.desktop"))
318       Если (GetExecPathFromDesktopFile(DesktopFilePath, ClionPath))
320         Возвращает ClionPath
324       Объявляет — TArray<FString> PathArray;
325       Вызывает FPlatformMisc::GetEnvironmentVariable(TEXT("PATH")).ParseIntoArray(PathArray, FPlatformMisc::GetPathVarDelimiter())
327       Перебор — for (const FString& Path : PathArray)
329         Если (Path.Contains("CLion"))
331           Записывает в ClionPath значение FPaths::Combine(Path, TEXT("clion.sh"))
332           Если (FPaths::FileExists(ClionPath))
334             Возвращает ClionPath
342 Возвращает TEXT("")
```

<a id="sym-137068"></a>

## FCLionSourceCodeAccessor::RefreshAvailability

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.h, строка 11 · prototype

```
void FCLionSourceCodeAccessor::RefreshAvailability()
```

[Разбор связанной реализации](symbols-0138.md#sym-137054)

Комментарий исходника

```
ISourceCodeAccessor implementation
```

<a id="sym-137069"></a>

## FCLionSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.h, строка 13 · prototype

```
bool FCLionSourceCodeAccessor::CanAccessSourceCode() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137056)

<a id="sym-137070"></a>

## FCLionSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.h, строка 15 · prototype

```
bool FCLionSourceCodeAccessor::DoesSolutionExist() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137057)

<a id="sym-137071"></a>

## FCLionSourceCodeAccessor::GetFName

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.h, строка 17 · prototype

```
FName FCLionSourceCodeAccessor::GetFName() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137059)

<a id="sym-137072"></a>

## FCLionSourceCodeAccessor::GetNameText

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.h, строка 19 · prototype

```
FText FCLionSourceCodeAccessor::GetNameText() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137060)

<a id="sym-137073"></a>

## FCLionSourceCodeAccessor::GetDescriptionText

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.h, строка 21 · prototype

```
FText FCLionSourceCodeAccessor::GetDescriptionText() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137058)

<a id="sym-137074"></a>

## FCLionSourceCodeAccessor::OpenSolution

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.h, строка 23 · prototype

```
bool FCLionSourceCodeAccessor::OpenSolution()
```

[Разбор связанной реализации](symbols-0138.md#sym-137062)

<a id="sym-137075"></a>

## FCLionSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.h, строка 25 · prototype

```
bool FCLionSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

[Разбор связанной реализации](symbols-0138.md#sym-137063)

<a id="sym-137076"></a>

## FCLionSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.h, строка 27 · prototype

```
bool FCLionSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber=0)
```

[Разбор связанной реализации](symbols-0138.md#sym-137061)

<a id="sym-137077"></a>

## FCLionSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.h, строка 29 · prototype

```
bool FCLionSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

[Разбор связанной реализации](symbols-0138.md#sym-137064)

<a id="sym-137078"></a>

## FCLionSourceCodeAccessor::AddSourceFiles

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.h, строка 31 · prototype

```
bool FCLionSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

[Разбор связанной реализации](symbols-0138.md#sym-137055)

<a id="sym-137079"></a>

## FCLionSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.h, строка 33 · prototype

```
bool FCLionSourceCodeAccessor::SaveAllOpenDocuments() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137065)

<a id="sym-137080"></a>

## FCLionSourceCodeAccessor::Tick

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.h, строка 39 · function

```
void FCLionSourceCodeAccessor::Tick(const float DeltaTime)
```

Границы Ctags · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-137081"></a>

## FCLionSourceCodeAccessor::FindExecutablePath

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/Private/CLionSourceCodeAccessor.h, строка 59 · prototype

```
FString FCLionSourceCodeAccessor::FindExecutablePath()
```

[Разбор связанной реализации](symbols-0138.md#sym-137067)

Комментарий исходника

```
Search for CLion installation
@return Executable path
```

<a id="sym-137082"></a>

## IMPLEMENT_MODULE

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FCodeLiteSourceCodeAccessModule,CodeLiteSourceCodeAccess)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-137083"></a>

## FCodeLiteSourceCodeAccessModule::StartupModule

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessModule.cpp, строка 11 · function

```
void FCodeLiteSourceCodeAccessModule::StartupModule()
```

AST · строки 11–16

```
13 Вызывает CodeLiteSourceCodeAccessor.Startup()
15 Вызывает IModularFeatures::Get().RegisterModularFeature(TEXT("SourceCodeAccessor"), &CodeLiteSourceCodeAccessor )
```

<a id="sym-137084"></a>

## FCodeLiteSourceCodeAccessModule::ShutdownModule

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessModule.cpp, строка 18 · function

```
void FCodeLiteSourceCodeAccessModule::ShutdownModule()
```

AST · строки 18–23

```
20 Вызывает IModularFeatures::Get().UnregisterModularFeature(TEXT("SourceCodeAccessor"), &CodeLiteSourceCodeAccessor)
22 Вызывает CodeLiteSourceCodeAccessor.Shutdown()
```

<a id="sym-137085"></a>

## FCodeLiteSourceCodeAccessModule::GetAccessor

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessModule.cpp, строка 25 · function

```
FCodeLiteSourceCodeAccessor & FCodeLiteSourceCodeAccessModule::GetAccessor()
```

Границы Ctags · строки 25–28

```
27 Возвращает CodeLiteSourceCodeAccessor
```

<a id="sym-137086"></a>

## FCodeLiteSourceCodeAccessModule::StartupModule

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessModule.h, строка 15 · prototype

```
void FCodeLiteSourceCodeAccessModule::StartupModule()
```

[Разбор связанной реализации](symbols-0138.md#sym-137083)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-137087"></a>

## FCodeLiteSourceCodeAccessModule::ShutdownModule

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessModule.h, строка 20 · prototype

```
void FCodeLiteSourceCodeAccessModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0138.md#sym-137084)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-137088"></a>

## FCodeLiteSourceCodeAccessModule::GetAccessor

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessModule.h, строка 22 · prototype

```
FCodeLiteSourceCodeAccessor & FCodeLiteSourceCodeAccessModule::GetAccessor()
```

[Разбор связанной реализации](symbols-0138.md#sym-137085)

<a id="sym-137089"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCodeLiteAccessor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-137090"></a>

## MakePath

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 16 · function

```
FString MakePath(const FString & InPath)
```

AST · строки 16–19

```
18 Возвращает TEXT("\"") + InPath.ReplaceQuotesWithEscapedQuotes() + TEXT("\"")
```

<a id="sym-137091"></a>

## FCodeLiteSourceCodeAccessor::Startup

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 21 · function

```
void FCodeLiteSourceCodeAccessor::Startup()
```

Передаёт управление GetSolutionPath без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–25

```
24 Вызывает GetSolutionPath()
```

<a id="sym-137092"></a>

## FCodeLiteSourceCodeAccessor::RefreshAvailability

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 27 · function

```
void FCodeLiteSourceCodeAccessor::RefreshAvailability()
```

AST · строки 27–46

```
29 Объявляет — FString OutURL;
30 Объявляет — int32 ReturnCode = -1;
32 Вызывает FPlatformProcess::ExecProcess(TEXT("/usr/bin/env"), TEXT("bash -c \"type -p codelite\""), &ReturnCode, &OutURL, nullptr)
33 Если (ReturnCode == 0)
35   Записывает в Location.URL значение OutURL.TrimStartAndEnd()
37 Иначе
40   Объявляет — FString URL = TEXT("/usr/bin/codelite");
41   Если (FPaths::FileExists(URL))
43     Записывает в Location.URL значение URL
```

<a id="sym-137093"></a>

## FCodeLiteSourceCodeAccessor::Shutdown

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 48 · function

```
void FCodeLiteSourceCodeAccessor::Shutdown()
```

AST · строки 48–51

```
49 Пустое тело функции.
```

<a id="sym-137094"></a>

## FCodeLiteSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 53 · function

```
bool FCodeLiteSourceCodeAccessor::CanAccessSourceCode() const
```

Возвращает результат Location.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает Location.IsValid()
```

<a id="sym-137095"></a>

## FCodeLiteSourceCodeAccessor::GetFName

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 58 · function

```
FName FCodeLiteSourceCodeAccessor::GetFName() const
```

Возвращает результат FName с аргументами "CodeLiteSourceCodeAccessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает FName("CodeLiteSourceCodeAccessor")
```

<a id="sym-137096"></a>

## FCodeLiteSourceCodeAccessor::GetNameText

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 63 · function

```
FText FCodeLiteSourceCodeAccessor::GetNameText() const
```

Возвращает результат LOCTEXT с аргументами "CodeLiteDisplayName", "CodeLite 10/11/12". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает LOCTEXT("CodeLiteDisplayName", "CodeLite 10/11/12")
```

<a id="sym-137097"></a>

## FCodeLiteSourceCodeAccessor::GetDescriptionText

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 68 · function

```
FText FCodeLiteSourceCodeAccessor::GetDescriptionText() const
```

Возвращает результат LOCTEXT с аргументами "CodeLiteDisplayDesc", "Open source code files in CodeLite". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает LOCTEXT("CodeLiteDisplayDesc", "Open source code files in CodeLite")
```

<a id="sym-137098"></a>

## FCodeLiteSourceCodeAccessor::OpenSolution

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 73 · function

```
bool FCodeLiteSourceCodeAccessor::OpenSolution()
```

AST · строки 73–81

```
75 Если (!Location.IsValid())
77   Возвращает false
80 Возвращает OpenSolutionAtPath(GetSolutionPath())
```

<a id="sym-137099"></a>

## FCodeLiteSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 83 · function

```
bool FCodeLiteSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

AST · строки 83–100

```
85 Если (!Location.IsValid())
87   Возвращает false
90 Объявляет — FString SolutionPath = InSolutionPath;
92 Если (!SolutionPath.EndsWith(TEXT(".workspace")))
94   Записывает в SolutionPath значение SolutionPath + TEXT(".workspace")
97 Объявляет — TArray<FString> Args;
98 Вызывает Args.Add(MakePath(SolutionPath))
99 Возвращает Launch(Args)
```

<a id="sym-137100"></a>

## FCodeLiteSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 102 · function

```
bool FCodeLiteSourceCodeAccessor::DoesSolutionExist() const
```

AST · строки 102–105

```
104 Возвращает FPaths::FileExists(GetSolutionPath())
```

<a id="sym-137101"></a>

## FCodeLiteSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 107 · function

```
bool FCodeLiteSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

AST · строки 107–124

```
109 Если (!Location.IsValid())
111   Возвращает false
114 Объявляет — FString SolutionDir = GetSolutionPath();
115 Объявляет — TArray<FString> Args;
116 Вызывает Args.Add(MakePath(SolutionDir))
118 Перебор — for (const FString& SourcePath : AbsoluteSourcePaths)
120   Вызывает Args.Add(MakePath(SourcePath))
123 Возвращает Launch(Args)
```

<a id="sym-137102"></a>

## FCodeLiteSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 126 · function

```
bool FCodeLiteSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber)
```

AST · строки 126–141

```
128 Если (!Location.IsValid())
130   Возвращает false
133 Записывает в LineNumber значение LineNumber > 0 ? LineNumber : 1
135 Объявляет — FString SolutionDir = GetSolutionPath();
136 Объявляет — TArray<FString> Args;
137 Вызывает Args.Add(MakePath(SolutionDir))
138 Вызывает Args.Add(MakePath(FullPath) + FString::Printf(TEXT(" --line=%d"), LineNumber))
140 Возвращает Launch(Args)
```

<a id="sym-137103"></a>

## FCodeLiteSourceCodeAccessor::AddSourceFiles

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 143 · function

```
bool FCodeLiteSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 143–147

```
146 Возвращает false
```

<a id="sym-137104"></a>

## FCodeLiteSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 149 · function

```
bool FCodeLiteSourceCodeAccessor::SaveAllOpenDocuments() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 149–153

```
152 Возвращает false
```

<a id="sym-137105"></a>

## FCodeLiteSourceCodeAccessor::Tick

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 155 · function

```
void FCodeLiteSourceCodeAccessor::Tick(const float DeltaTime)
```

AST · строки 155–158

```
156 Пустое тело функции.
```

<a id="sym-137106"></a>

## FCodeLiteSourceCodeAccessor::GetSolutionPath

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 160 · function

```
FString FCodeLiteSourceCodeAccessor::GetSolutionPath() const
```

AST · строки 160–191

```
162 Объявляет — FScopeLock Lock(&CachedSolutionPathCriticalSection);
164 Если (IsInGameThread())
166   Записывает в CachedSolutionPath значение FPaths::ConvertRelativePathToFull(FPaths::ProjectDir())
168   Объявляет — FString PrimaryProjectPath;
169   Если (!FFileHelper::LoadFileToString(PrimaryProjectPath, *(FPaths::EngineIntermediateDir() / TEXT("ProjectFiles") / TEXT("PrimaryProjectPath.txt"))) || (PrimaryProjectPath.TrimStartAndEndInline(), PrimaryProjectPath.IsEmpty()))
172     Объявляет — const FProjectDescriptor* CurrentProject = IProjectManager::Get().GetCurrentProject();
173     Объявляет — const FString ProjectDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
175     Если ((CurrentProject == nullptr || CurrentProject->Modules.Num() == 0) || !FUProjectDictionary::GetDefault().IsForeignProject(ProjectDir))
177       Записывает в PrimaryProjectPath значение FPaths::RootDir() / TEXT("UE5")
179     Иначе
181       Объявляет — const FString BaseName = FApp::HasProjectName() ? FApp::GetProjectName() : FPaths::GetBaseFilename(ProjectDir);
182       Записывает в PrimaryProjectPath значение ProjectDir / BaseName
186   Записывает в CachedSolutionPath значение PrimaryProjectPath + TEXT(".workspace")
187   Вызывает FPaths::NormalizeFilename(CachedSolutionPath)
190 Возвращает CachedSolutionPath
```

<a id="sym-137107"></a>

## FCodeLiteSourceCodeAccessor::Launch

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.cpp, строка 193 · function

```
bool FCodeLiteSourceCodeAccessor::Launch(const TArray<FString> & InArgs)
```

AST · строки 193–218

```
195 Если (Location.IsValid())
197   Объявляет — FString ArgsString;
198   Перебор — for (const FString& Arg : InArgs)
200     Вызывает ArgsString.Append(Arg)
201     Вызывает ArgsString.Append(TEXT(" "))
204   Объявляет — uint32 ProcessID;
205   Объявляет — FProcHandle hProcess = FPlatformProcess::CreateProc(*Location.URL, *ArgsString, true, false, false, &ProcessID, 0, nullptr, nullptr, nullptr);
206   Если (hProcess.IsValid())
208     Вызывает FPlatformProcess::CloseProc(hProcess)
209     Возвращает true
211   Иначе
213     Возвращает false
217 Возвращает false
```

<a id="sym-137108"></a>

## FCodeLiteSourceCodeAccessor::RefreshAvailability

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 14 · prototype

```
void FCodeLiteSourceCodeAccessor::RefreshAvailability()
```

[Разбор связанной реализации](symbols-0138.md#sym-137092)

Комментарий исходника

```
Call if we've likely modified the availability of the source code accessor.
```

<a id="sym-137109"></a>

## FCodeLiteSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 19 · prototype

```
bool FCodeLiteSourceCodeAccessor::CanAccessSourceCode() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137094)

Комментарий исходника

```
Can we access source code.
```

<a id="sym-137110"></a>

## FCodeLiteSourceCodeAccessor::GetFName

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 24 · prototype

```
FName FCodeLiteSourceCodeAccessor::GetFName() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137095)

Комментарий исходника

```
Get the name of this accessor. Will be used as a unique identifier.
```

<a id="sym-137111"></a>

## FCodeLiteSourceCodeAccessor::GetNameText

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 29 · prototype

```
FText FCodeLiteSourceCodeAccessor::GetNameText() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137096)

Комментарий исходника

```
Get the name of this accessor.
```

<a id="sym-137112"></a>

## FCodeLiteSourceCodeAccessor::GetDescriptionText

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 34 · prototype

```
FText FCodeLiteSourceCodeAccessor::GetDescriptionText() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137097)

Комментарий исходника

```
Get the descriptor of this accessor.
```

<a id="sym-137113"></a>

## FCodeLiteSourceCodeAccessor::OpenSolution

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 39 · prototype

```
bool FCodeLiteSourceCodeAccessor::OpenSolution()
```

[Разбор связанной реализации](symbols-0138.md#sym-137098)

Комментарий исходника

```
Open the CodeLite Workspace for editing.
```

<a id="sym-137114"></a>

## FCodeLiteSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 44 · prototype

```
bool FCodeLiteSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

[Разбор связанной реализации](symbols-0138.md#sym-137099)

Комментарий исходника

```
Open the CodeLite Workspace for editing.
```

<a id="sym-137115"></a>

## FCodeLiteSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 49 · prototype

```
bool FCodeLiteSourceCodeAccessor::DoesSolutionExist() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137100)

Комментарий исходника

```
Open the CodeLite Workspace for editing.
```

<a id="sym-137116"></a>

## FCodeLiteSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 54 · prototype

```
bool FCodeLiteSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber=0)
```

[Разбор связанной реализации](symbols-0138.md#sym-137102)

Комментарий исходника

```
Open a file at a specific line and optional column.
```

<a id="sym-137117"></a>

## FCodeLiteSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 59 · prototype

```
bool FCodeLiteSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

[Разбор связанной реализации](symbols-0138.md#sym-137101)

Комментарий исходника

```
Open a group of files.
```

<a id="sym-137118"></a>

## FCodeLiteSourceCodeAccessor::AddSourceFiles

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 64 · prototype

```
bool FCodeLiteSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

[Разбор связанной реализации](symbols-0138.md#sym-137103)

Комментарий исходника

```
Add a group of files.
```

<a id="sym-137119"></a>

## FCodeLiteSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 69 · prototype

```
bool FCodeLiteSourceCodeAccessor::SaveAllOpenDocuments() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137104)

Комментарий исходника

```
Save all open files.
```

<a id="sym-137120"></a>

## FCodeLiteSourceCodeAccessor::Tick

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 75 · prototype

```
void FCodeLiteSourceCodeAccessor::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0138.md#sym-137105)

Комментарий исходника

```
Tick this source code accessor
@param DeltaTime Delta time (in seconds) since the last call to Tick
```

<a id="sym-137121"></a>

## FCodeLiteSourceCodeAccessor::Startup

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 80 · prototype

```
void FCodeLiteSourceCodeAccessor::Startup()
```

[Разбор связанной реализации](symbols-0138.md#sym-137091)

Комментарий исходника

```
Initialize the accessor.
```

<a id="sym-137122"></a>

## FCodeLiteSourceCodeAccessor::Shutdown

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 85 · prototype

```
void FCodeLiteSourceCodeAccessor::Shutdown()
```

[Разбор связанной реализации](symbols-0138.md#sym-137093)

Комментарий исходника

```
Deinitialize the accessor.
```

<a id="sym-137123"></a>

## FCodeLiteSourceCodeAccessor::FLocation::IsValid

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 91 · function

```
bool FCodeLiteSourceCodeAccessor::FLocation::IsValid() const
```

AST · строки 91–94

```
93 Возвращает URL.Len() > 0
```

<a id="sym-137124"></a>

## FCodeLiteSourceCodeAccessor::GetSolutionPath

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 109 · prototype

```
FString FCodeLiteSourceCodeAccessor::GetSolutionPath() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137106)

Комментарий исходника

```
Gets solution path
```

<a id="sym-137125"></a>

## FCodeLiteSourceCodeAccessor::Launch

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/Private/CodeLiteSourceCodeAccessor.h, строка 111 · prototype

```
bool FCodeLiteSourceCodeAccessor::Launch(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0138.md#sym-137107)

<a id="sym-137126"></a>

## LLM_DEFINE_TAG

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 35 · prototype

```
LLM_DEFINE_TAG(Concert_DisasterRecoveryClient)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-137127"></a>

## DEFINE_LOG_CATEGORY

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY(LogDisasterRecovery)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-137128"></a>

## DisasterRecoveryUtil::IsRecoveryServiceHostedInCrashReporter

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 44 · function

```
bool DisasterRecoveryUtil::IsRecoveryServiceHostedInCrashReporter()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–48

```
47 Возвращает false
```

<a id="sym-137129"></a>

## DisasterRecoveryUtil::GetDisasterRecoveryServiceExeName

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 53 · function

```
FString DisasterRecoveryUtil::GetDisasterRecoveryServiceExeName()
```

AST · строки 53–63

```
55 Если (IsRecoveryServiceHostedInCrashReporter())
57   Возвращает TEXT("CrashReporterClientEditor")
59 Иначе
61   Возвращает TEXT("UnrealRecoverySvc")
```

<a id="sym-137130"></a>

## FDisasterRecoveryClientModule::StartupModule

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 72 · function

```
void FDisasterRecoveryClientModule::StartupModule()
```

AST · строки 72–123

```
74 Вызывает LLM_SCOPE_BYTAG(Concert_DisasterRecoveryClient)
76 Если (!FApp::HasProjectName())
78   Вызывает UE_LOGF(LogDisasterRecovery, Warning, "The current project doesn't have any name. Recovery Hub will be disabled! Please set your project name.")
79   Завершает вызов без значения
82 Записывает в Role значение TEXT("DisasterRecovery")
85 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FDisasterRecoveryClientModule::HandleAppPreExit)
88 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FDisasterRecoveryClientModule::OnEngineInitComplete)
91 Вызывает FConcertFrontendStyle::Initialize()
93 Объявляет — const FString DisasterRecoveryServerName = RecoveryService::GetRecoveryServerName();
94 Объявляет — const FString DisasterRecoverySessionName = RecoveryService::MakeSessionName();
97 Объявляет — UConcertClientConfig* ClientConfig = NewObject<UConcertClientConfig>();
98 Записывает в ClientConfig->bIsHeadless значение true
99 Записывает в ClientConfig->bInstallEditorToolbarButton значение false
100 Записывает в ClientConfig->bAutoConnect значение false
101 Записывает в ClientConfig->DefaultServerURL значение DisasterRecoveryServerName
102 Записывает в ClientConfig->DefaultSessionName значение DisasterRecoverySessionName
103 Записывает в ClientConfig->DefaultSaveSessionAs значение DisasterRecoverySessionName
105 Записывает в ClientConfig->EndpointSettings.RemoteEndpointTimeoutSeconds значение 0
106 Записывает в ClientConfig->ClientSettings.ClientAuthenticationKey значение DisasterRecoveryServerName
109 Записывает в DisasterRecoveryClient значение IConcertSyncClientModule::Get().CreateClient(Role)
110 Вызывает DisasterRecoveryClient->SetFileSharingService(MakeShared<FConcertLocalFileSharingService>(Role))
111 Вызывает DisasterRecoveryClient->Startup(ClientConfig, EConcertSyncSessionFlags::Default_DisasterRecoverySession)
114 Вызывает IConcertSyncClientModule::Get().OnClientCreated().AddRaw(this, &FDisasterRecoveryClientModule::HandleConcertSyncClientCreated)
115 Перебор — for (TSharedRef<IConcertSyncClient> Client : IConcertSyncClientModule::Get().GetClients())
117   Вызывает Client->OnSyncSessionStartup().AddRaw(this, &FDisasterRecoveryClientModule::HandleSyncSessionStartup)
118   Вызывает Client->OnSyncSessionShutdown().AddRaw(this, &FDisasterRecoveryClientModule::HandleSyncSessionShutdown)
122 Вызывает RegisterSettings()
```

<a id="sym-137131"></a>

## FDisasterRecoveryClientModule::ShutdownModule

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 125 · function

```
void FDisasterRecoveryClientModule::ShutdownModule()
```

AST · строки 125–153

```
127 Вызывает LLM_SCOPE_BYTAG(Concert_DisasterRecoveryClient)
129 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.RemoveAll(this)
132 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
133 Вызывает HandleAppPreExit()
136 Если (IConcertSyncClientModule::IsAvailable())
138   Вызывает IConcertSyncClientModule::Get().OnClientCreated().RemoveAll(this)
139   Перебор — for (TSharedRef<IConcertSyncClient> Client : IConcertSyncClientModule::Get().GetClients())
141     Вызывает Client->OnSyncSessionStartup().RemoveAll(this)
142     Вызывает Client->OnSyncSessionShutdown().RemoveAll(this)
146 Ветка препроцессора — #if WITH_EDITOR
148   Вызывает UnregisterTabSpawner()
152 Вызывает UnregisterSettings()
```

<a id="sym-137132"></a>

## FDisasterRecoveryClientModule::GetClient

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 155 · function

```
TSharedPtr<IConcertSyncClient> FDisasterRecoveryClientModule::GetClient() const
```

AST · строки 155–158

```
157 Возвращает DisasterRecoveryClient
```

<a id="sym-137133"></a>

## FDisasterRecoveryClientModule::RegisterSettings

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 161 · function

```
void FDisasterRecoveryClientModule::RegisterSettings()
```

AST · строки 161–175

```
163 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
165   Объявляет — ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings(DisasterRecoveryUtil::GetSettingsContainerName(), DisasterRecoveryUtil::GetSettingsCategoryName(), DisasterRecoveryUtil::GetSettingsSectionName(), LOCTEXT("DisasterRecoverySettingsName", "Recovery Hub"), LOCTEXT("DisasterRecoverySettingsDescription", "Configure the Recovery Hub Settings."), GetMutableDefault<UDisasterRecoverClientConfig>());
170   Если (SettingsSection.IsValid())
172     Вызывает SettingsSection->OnModified().BindRaw(this, &FDisasterRecoveryClientModule::HandleSettingsSaved)
```

<a id="sym-137134"></a>

## FDisasterRecoveryClientModule::UnregisterSettings

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 177 · function

```
void FDisasterRecoveryClientModule::UnregisterSettings()
```

AST · строки 177–183

```
179 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
181   Вызывает SettingsModule->UnregisterSettings(DisasterRecoveryUtil::GetSettingsContainerName(), DisasterRecoveryUtil::GetSettingsCategoryName(), DisasterRecoveryUtil::GetSettingsSectionName())
```

<a id="sym-137135"></a>

## FDisasterRecoveryClientModule::HandleSettingsSaved

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 185 · function

```
bool FDisasterRecoveryClientModule::HandleSettingsSaved()
```

AST · строки 185–200

```
187 Вызывает check (DisasterRecoveryClient)
189 Объявляет — const UDisasterRecoverClientConfig* Config = GetDefault<UDisasterRecoverClientConfig>();
190 Если (SessionManager && !Config->bIsEnabled)
192   Вызывает SessionManager->LeaveSession()
194 Иначе
194   Если (Config->bIsEnabled && (!SessionManager || !SessionManager->HasInProgressSession()))
196     Вызывает StartDisasterRecoveryService()
199 Возвращает true
```

<a id="sym-137136"></a>

## FDisasterRecoveryClientModule::RegisterTabSpawner

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 203 · function

```
void FDisasterRecoveryClientModule::RegisterTabSpawner()
```

AST · строки 203–224

```
205 Объявляет — TSharedPtr<FWorkspaceItem> WorkspaceGroup = WorkspaceMenu::GetMenuStructure().GetToolsCategory();
206 Если (bTabSpawnerRegistrated)
208   Вызывает UnregisterTabSpawner()
211 Записывает в bTabSpawnerRegistrated значение true
213 Объявляет — FTabSpawnerEntry& BrowserSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(DisasterRecoveryUtil::RecoveryHubTabName, FOnSpawnTab::CreateRaw(this, &FDisasterRecoveryClientModule::SpawnRecoveryHub)) .SetIcon(FSlateIcon(FConcertFrontendStyle::GetStyleSetName(), TEXT("Concert.RecoveryHub"))) .SetDisplayName(LOCTEXT("RecoveryHubTabTitle", "Recovery Hub")) .SetTooltipText(LOCTEXT("RecoveryHubTabTooltip", "Open the Recovery Hub")) .SetMenuType(ETabSpawnerMenuType::Enabled);
220 Если (WorkspaceGroup.IsValid())
222   Вызывает BrowserSpawnerEntry.SetGroup(WorkspaceGroup.ToSharedRef())
```

<a id="sym-137137"></a>

## FDisasterRecoveryClientModule::UnregisterTabSpawner

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 226 · function

```
void FDisasterRecoveryClientModule::UnregisterTabSpawner()
```

AST · строки 226–230

```
228 Записывает в bTabSpawnerRegistrated значение false
229 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(DisasterRecoveryUtil::RecoveryHubTabName)
```

<a id="sym-137138"></a>

## FDisasterRecoveryClientModule::SpawnRecoveryHub

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 232 · function

```
TSharedRef<SDockTab> FDisasterRecoveryClientModule::SpawnRecoveryHub(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 232–238

```
234 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab).TabRole(ETabRole::NomadTab);
235 Объявляет — TSharedRef<SDisasterRecoveryHub> RecoveryHub = SNew(SDisasterRecoveryHub, DockTab, SpawnTabArgs.GetOwnerWindow(), SessionManager);
236 Вызывает DockTab->SetContent(RecoveryHub)
237 Возвращает DockTab
```

<a id="sym-137139"></a>

## FDisasterRecoveryClientModule::OnEngineInitComplete

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 241 · function

```
void FDisasterRecoveryClientModule::OnEngineInitComplete()
```

Передаёт управление StartDisasterRecoveryService без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает StartDisasterRecoveryService()
```

<a id="sym-137140"></a>

## FDisasterRecoveryClientModule::HandleAppPreExit

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 247 · function

```
void FDisasterRecoveryClientModule::HandleAppPreExit()
```

AST · строки 247–263

```
250 Если (!UObjectInitialized())
252   Завершает вызов без значения
256 Вызывает SessionManager.Reset()
258 Если (DisasterRecoveryClient)
260   Вызывает DisasterRecoveryClient->Shutdown()
261   Вызывает DisasterRecoveryClient.Reset()
```

<a id="sym-137141"></a>

## FDisasterRecoveryClientModule::HandleConcertSyncClientCreated

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 265 · function

```
void FDisasterRecoveryClientModule::HandleConcertSyncClientCreated(TSharedRef<IConcertSyncClient> Client)
```

AST · строки 265–272

```
267 Если (Client->GetConcertClient()->GetRole() != Role)
269   Вызывает Client->OnSyncSessionStartup().AddRaw(this, &FDisasterRecoveryClientModule::HandleSyncSessionStartup)
270   Вызывает Client->OnSyncSessionShutdown().AddRaw(this, &FDisasterRecoveryClientModule::HandleSyncSessionShutdown)
```

<a id="sym-137142"></a>

## FDisasterRecoveryClientModule::HandleSyncSessionStartup

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 274 · function

```
void FDisasterRecoveryClientModule::HandleSyncSessionStartup(const IConcertSyncClient * SyncClient)
```

AST · строки 274–280

```
276 Если (DisasterRecoveryClient.Get() != SyncClient)
278   Вызывает SetIgnoreOnRestoreState(!IsCompatibleWithOtherConcertSessions(SyncClient, /*SyncClientShuttingDownSession*/nullptr))
```

<a id="sym-137143"></a>

## FDisasterRecoveryClientModule::HandleSyncSessionShutdown

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 282 · function

```
void FDisasterRecoveryClientModule::HandleSyncSessionShutdown(const IConcertSyncClient * SyncClient)
```

AST · строки 282–288

```
284 Если (DisasterRecoveryClient.Get() != SyncClient)
286   Вызывает SetIgnoreOnRestoreState(!IsCompatibleWithOtherConcertSessions(/*SyncClientStartingSession*/nullptr, SyncClient))
```

<a id="sym-137144"></a>

## FDisasterRecoveryClientModule::GetDisasterRecoveryServicePath

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 290 · function

```
FString FDisasterRecoveryClientModule::GetDisasterRecoveryServicePath()
```

AST · строки 290–308

```
292 Объявляет — auto GetDisasterRecoveryServicePathForBuildConfiguration = [](const EBuildConfiguration InBuildConfiguration) -> FString { FString ServicePath = FPlatformProcess::GenerateApplicationPath(DisasterRecoveryUtil::GetDisasterRecoveryServiceExeName(), InBuildConfiguration); return FPaths::FileExists(ServicePath) ? ServicePath : FString(); };
299 Объявляет — FString ServicePath = GetDisasterRecoveryServicePathForBuildConfiguration(FApp::GetBuildConfiguration());
302 Если (ServicePath.IsEmpty() && FApp::GetBuildConfiguration() != EBuildConfiguration::Development)
304   Записывает в ServicePath значение GetDisasterRecoveryServicePathForBuildConfiguration(EBuildConfiguration::Development)
307 Возвращает ServicePath
```

<a id="sym-137145"></a>

## FDisasterRecoveryClientModule::GetDisasterRecoveryServicePath::__anon5e667e6c0102

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 293 · function

```
FString FDisasterRecoveryClientModule::GetDisasterRecoveryServicePath::__anon5e667e6c0102(const EBuildConfiguration InBuildConfiguration)
```

Лямбда AST · строки 293–296

```
292 Захват лямбды — []
294 Объявляет — FString ServicePath = FPlatformProcess::GenerateApplicationPath(DisasterRecoveryUtil::GetDisasterRecoveryServiceExeName(), InBuildConfiguration);
295 Возвращает FPaths::FileExists(ServicePath) ? ServicePath : FString()
```

<a id="sym-137146"></a>

## FDisasterRecoveryClientModule::SpawnDisasterRecoveryServer

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 311 · function

```
bool FDisasterRecoveryClientModule::SpawnDisasterRecoveryServer(const FString & ServerName)
```

AST · строки 311–341

```
313 Вызывает check(!DisasterRecoveryUtil::IsRecoveryServiceHostedInCrashReporter())
315 Если (DisasterRecoveryServiceHandle.IsValid())
317   Возвращает true
321 Объявляет — const FString DisasterRecoveryServicePath = GetDisasterRecoveryServicePath();
322 Если (DisasterRecoveryServicePath.IsEmpty())
324   Вызывает UE_LOGF(LogDisasterRecovery, Warning, "Unreal Recovery Service application was not found. Recovery Hub will be disabled! Please build '%ls'.", *DisasterRecoveryUtil::GetDisasterRecoveryServiceExeName())
325   Возвращает false
328 Объявляет — FString DisasterRecoveryServiceCommandLine;
329 Обновляет DisasterRecoveryServiceCommandLine операцией += с FString::Printf(TEXT(" -ConcertServer=\"%s\""), *ServerName)
330 Обновляет DisasterRecoveryServiceCommandLine операцией += с FString::Printf(TEXT(" -EditorPID=%d"), FPlatformProcess::GetCurrentProcessId())
333 Записывает в DisasterRecoveryServiceHandle значение FPlatformProcess::CreateProc(*DisasterRecoveryServicePath, *DisasterRecoveryServiceCommandLine, true, true, true, nullptr, 0, nullptr, nullptr, nullptr)
334 Если (!DisasterRecoveryServiceHandle.IsValid())
336   Вызывает UE_LOGF(LogDisasterRecovery, Error, "Failed to launch Recovery Service application. Recovery Hub will be disabled!")
337   Возвращает false
340 Возвращает true
```

<a id="sym-137147"></a>

## FDisasterRecoveryClientModule::StartDisasterRecoveryService

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 344 · function

```
void FDisasterRecoveryClientModule::StartDisasterRecoveryService()
```

AST · строки 344–435

```
346 Вызывает LLM_SCOPE_BYTAG(Concert_DisasterRecoveryClient)
349 Если (!SessionManager)
352   Если (!DisasterRecoveryUtil::IsRecoveryServiceHostedInCrashReporter() && !SpawnDisasterRecoveryServer(RecoveryService::GetRecoveryServerName()))
354     Завершает вызов без значения
358   Записывает в SessionManager значение MakeShared<FDisasterRecoverySessionManager>(Role, DisasterRecoveryClient)
360   Ветка препроцессора — #if WITH_EDITOR
362     Вызывает RegisterTabSpawner()
366   Вызывает SetIgnoreOnRestoreState(!IsCompatibleWithOtherConcertSessions(/*SyncClientStartingSession*/nullptr, /*SyncClientShuttingDownSession*/nullptr))
369   Если (!GetDefault<UDisasterRecoverClientConfig>()->bIsEnabled)
371     Завершает вызов без значения
375   Если (GUnrealEd)
377     Вызывает GUnrealEd->GetPackageAutoSaver().DisableRestorePromptAndDeclinePackageRecovery()
382 Если (FApp::IsUnattended())
384   Вызывает UE_LOGF(LogDisasterRecovery, Display, "Skipped recovery process. The application was launched in unattended mode. Previous sessions will be available from recovery hub 'recent' list.")
385   Вызывает SessionManager->CreateAndJoinSession()
386   Завершает вызов без значения
390 Объявляет — TWeakPtr<FDisasterRecoverySessionManager> WeakSessionManager = SessionManager;
393 Вызывает SessionManager->HasRecoverableCandidates().Next([WeakSessionManager](bool CandidateFound) { TSharedPtr<FDisasterRecoverySessionManager> SessionManagerPin = WeakSessionManager.Pin(); if (!SessionManagerPin || !GetDefault<UDisasterRecoverClientConfig>()->bIsEnabled) { return; // The FDisasterRecoveryClientModule instance was deleted or the recovery disabled. } if (!CandidateFound) { SessionManagerPin->CreateAndJoinSession(); return; } // Launch the recovery hub UI. TSharedRef<SWindow> NewWindow = SNew(SWindow) .Title(LOCTEXT("RecoveryTitle", "Recovery Hub")) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(1200, 800)) .IsTopmostWindow(true) // Keep it on top. Cannot be modal at the moment because Concert doesn't tick during a modal dialog.
				.SupportsMaximize(true)
				.SupportsMinimize(false);

			TSharedRef<SDisasterRecoveryHub> RecoveryHub =
				SNew(SDisasterRecoveryHub, nullptr, NewWindow, SessionManagerPin)
				.IntroductionText(LOCTEXT("RecoveryIntroductionText", "An abnormal Editor termination was detected for this project. You can recover up to the last operation recorded or to a previous state."))
				.IsRecoveryMode(true);

			NewWindow->SetContent(RecoveryHub);
			NewWindow->SetOnWindowClosed(FOnWindowClosed::CreateLambda([WeakSessionManager](const TSharedRef<SWindow>&)
			{
				if (TSharedPtr<FDisasterRecoverySessionManager> SessionManagerPin = WeakSessionManager.Pin())
				{
					if (!SessionManagerPin->HasInProgressSession() && GetDefault<UDisasterRecoverClientConfig>()->bIsEnabled) // The user clicked 'Cancel' or closed the window without restoring anything. { SessionManagerPin->CreateAndJoinSession(); } } })); FSlateApplication::Get().AddWindow(NewWindow, true); })
```

<a id="sym-137148"></a>

## FDisasterRecoveryClientModule::StartDisasterRecoveryService::__anon5e667e6c0202

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 394 · function

```
FDisasterRecoveryClientModule::StartDisasterRecoveryService::__anon5e667e6c0202(bool CandidateFound)
```

Лямбда AST · строки 394–434

```
393 Захват лямбды — [WeakSessionManager]
395 Объявляет — TSharedPtr<FDisasterRecoverySessionManager> SessionManagerPin = WeakSessionManager.Pin();
396 Если (!SessionManagerPin || !GetDefault<UDisasterRecoverClientConfig>()->bIsEnabled)
398   Завершает вызов без значения
401 Если (!CandidateFound)
403   Вызывает SessionManagerPin->CreateAndJoinSession()
404   Завершает вызов без значения
408 Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow) .Title(LOCTEXT("RecoveryTitle", "Recovery Hub")) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(1200, 800)) .IsTopmostWindow(true) // Keep it on top. Cannot be modal at the moment because Concert doesn't tick during a modal dialog. .SupportsMaximize(true) .SupportsMinimize(false);
416 Объявляет — TSharedRef<SDisasterRecoveryHub> RecoveryHub = SNew(SDisasterRecoveryHub, nullptr, NewWindow, SessionManagerPin) .IntroductionText(LOCTEXT("RecoveryIntroductionText", "An abnormal Editor termination was detected for this project. You can recover up to the last operation recorded or to a previous state.")) .IsRecoveryMode(true);
421 Вызывает NewWindow->SetContent(RecoveryHub)
422 Вызывает NewWindow->SetOnWindowClosed(FOnWindowClosed::CreateLambda([WeakSessionManager](const TSharedRef<SWindow>&) { if (TSharedPtr<FDisasterRecoverySessionManager> SessionManagerPin = WeakSessionManager.Pin()) { if (!SessionManagerPin->HasInProgressSession() && GetDefault<UDisasterRecoverClientConfig>()->bIsEnabled) // The user clicked 'Cancel' or closed the window without restoring anything. { SessionManagerPin->CreateAndJoinSession(); } } }))
433 Вызывает FSlateApplication::Get().AddWindow(NewWindow, true)
```

<a id="sym-137149"></a>

## FDisasterRecoveryClientModule::StartDisasterRecoveryService::__anon5e667e6c0202::__anon5e667e6c0302

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 423 · function

```
FDisasterRecoveryClientModule::StartDisasterRecoveryService::__anon5e667e6c0202::__anon5e667e6c0302(const TSharedRef<SWindow>&)
```

Лямбда AST · строки 423–431

```
422 Захват лямбды — [WeakSessionManager]
424 Если (TSharedPtr<FDisasterRecoverySessionManager> SessionManagerPin = WeakSessionManager.Pin())
426   Если (!SessionManagerPin->HasInProgressSession() && GetDefault<UDisasterRecoverClientConfig>()->bIsEnabled)
428     Вызывает SessionManagerPin->CreateAndJoinSession()
```

<a id="sym-137150"></a>

## FDisasterRecoveryClientModule::IsCompatibleWithOtherConcertSessions

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 438 · function

```
bool FDisasterRecoveryClientModule::IsCompatibleWithOtherConcertSessions(const IConcertSyncClient * SyncClientStartingSession,const IConcertSyncClient * SyncClientShuttingDownSession) const
```

AST · строки 438–464

```
441 Вызывает checkf(IConcertSyncClientModule::Get().GetClients().Num() <= 2, TEXT("Expected 1 recovery client + 1 multi-user client at max."))
444 Перебор — for (const TSharedRef<IConcertSyncClient>& SyncClient : IConcertSyncClientModule::Get().GetClients())
446   Если (SyncClient == DisasterRecoveryClient || &SyncClient.Get() == SyncClientShuttingDownSession)
448     Переходит к следующей итерации — continue;
450   Иначе
450     Если (&SyncClient.Get() == SyncClientStartingSession)
452       Если (!IsCompatibleWithConcertClient(&SyncClient.Get()))
454         Возвращает false
457     Иначе
457       Если (SyncClient->GetWorkspace() && !IsCompatibleWithConcertClient(&SyncClient.Get()))
459         Возвращает false
463 Возвращает true
```

<a id="sym-137151"></a>

## FDisasterRecoveryClientModule::IsCompatibleWithConcertClient

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 466 · function

```
bool FDisasterRecoveryClientModule::IsCompatibleWithConcertClient(const IConcertSyncClient * SyncClient) const
```

AST · строки 466–474

```
468 Вызывает check(SyncClient != DisasterRecoveryClient.Get())
469 Вызывает checkf(SyncClient->GetConcertClient()->GetRole() == TEXT("MultiUser"), TEXT("A new Concert role was added, check if this role can run concurrently with recovery service."))
473 Возвращает SyncClient->GetConcertClient()->GetRole() != TEXT("MultiUser")
```

<a id="sym-137152"></a>

## FDisasterRecoveryClientModule::SetIgnoreOnRestoreState

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 477 · function

```
void FDisasterRecoveryClientModule::SetIgnoreOnRestoreState(bool bIgnore)
```

AST · строки 477–483

```
479 Если (TSharedPtr<IConcertClientWorkspace> Workspace = DisasterRecoveryClient ? DisasterRecoveryClient->GetWorkspace() : TSharedPtr<IConcertClientWorkspace>())
481   Вызывает Workspace->SetIgnoreOnRestoreFlagForEmittedActivities(bIgnore)
```

<a id="sym-137153"></a>

## IMPLEMENT_MODULE

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryClientModule.cpp, строка 504 · prototype

```
IMPLEMENT_MODULE(FDisasterRecoveryClientModule,DisasterRecoveryClient)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-137154"></a>

## FDisasterRecoverySession::IsLive

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionInfo.h, строка 58 · function

```
bool FDisasterRecoverySession::IsLive() const
```

Результат определяет оператор != для левого операнда ClientProcessId и правого операнда 0.

AST · строки 58–58

```
58 Возвращает ClientProcessId != 0
```

<a id="sym-137155"></a>

## FDisasterRecoverySession::IsRecent

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionInfo.h, строка 61 · function

```
bool FDisasterRecoverySession::IsRecent() const
```

AST · строки 61–61

```
61 Возвращает EnumHasAnyFlags(static_cast<EDisasterRecoverySessionFlags>(Flags), EDisasterRecoverySessionFlags::Recent)
```

<a id="sym-137156"></a>

## FDisasterRecoverySession::IsImported

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionInfo.h, строка 64 · function

```
bool FDisasterRecoverySession::IsImported() const
```

AST · строки 64–64

```
64 Возвращает EnumHasAnyFlags(static_cast<EDisasterRecoverySessionFlags>(Flags), EDisasterRecoverySessionFlags::Imported)
```

<a id="sym-137157"></a>

## FDisasterRecoverySession::WasDebuggerAttached

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionInfo.h, строка 67 · function

```
bool FDisasterRecoverySession::WasDebuggerAttached() const
```

AST · строки 67–67

```
67 Возвращает EnumHasAnyFlags(static_cast<EDisasterRecoverySessionFlags>(Flags), EDisasterRecoverySessionFlags::DebuggerAttached)
```

<a id="sym-137158"></a>

## FDisasterRecoverySession::WasAbnormallyTerminated

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionInfo.h, строка 70 · function

```
bool FDisasterRecoverySession::WasAbnormallyTerminated() const
```

AST · строки 70–70

```
70 Возвращает EnumHasAnyFlags(static_cast<EDisasterRecoverySessionFlags>(Flags), EDisasterRecoverySessionFlags::AbnormalTerminaison)
```

<a id="sym-137159"></a>

## FDisasterRecoverySession::IsUnreviewedCrash

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionInfo.h, строка 73 · function

```
bool FDisasterRecoverySession::IsUnreviewedCrash() const
```

AST · строки 73–73

```
73 Возвращает WasAbnormallyTerminated() && !IsLive() && !IsRecent() && !IsImported()
```

<a id="sym-137160"></a>

## FDisasterRecoverySession::IsMounted

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionInfo.h, строка 76 · function

```
bool FDisasterRecoverySession::IsMounted() const
```

Результат определяет оператор != для левого операнда MountedByProcessId и правого операнда 0.

AST · строки 76–76

```
76 Возвращает MountedByProcessId != 0
```

<a id="sym-137161"></a>

## FDisasterRecoverySession::operator ==

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionInfo.h, строка 79 · function

```
bool FDisasterRecoverySession::operator ==(const FDisasterRecoverySession & Other) const
```

AST · строки 79–87

```
81 Возвращает RepositoryId == Other.RepositoryId && RepositoryRootDir == Other.RepositoryRootDir && SessionName == Other.SessionName && MountedByProcessId == Other.MountedByProcessId && ClientProcessId == Other.ClientProcessId && Flags == Other.Flags
```

<a id="sym-137162"></a>

## FDisasterRecoverySession::operator !=

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionInfo.h, строка 90 · function

```
bool FDisasterRecoverySession::operator !=(const FDisasterRecoverySession & Other) const
```

AST · строки 90–93

```
92 Возвращает !operator==(Other)
```

<a id="sym-137163"></a>

## DisasterRecoveryUtil::GetOperationAbortedMessage

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 33 · function

```
FText DisasterRecoveryUtil::GetOperationAbortedMessage()
```

Возвращает результат LOCTEXT с аргументами "AbortedMessage", "The operation was aborted.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("AbortedMessage", "The operation was aborted.")
```

<a id="sym-137164"></a>

## DisasterRecoveryUtil::IsSameExecutable

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 39 · function

```
bool DisasterRecoveryUtil::IsSameExecutable(int32 LhsProcessId,int32 RhsProcessId)
```

AST · строки 39–42

```
41 Возвращает FPaths::GetPathLeaf(FPlatformProcess::GetApplicationName(LhsProcessId)) == FPaths::GetPathLeaf(FPlatformProcess::GetApplicationName(RhsProcessId))
```

<a id="sym-137165"></a>

## DisasterRecoveryUtil::IsRecoveryClientProcessRunning

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 45 · function

```
bool DisasterRecoveryUtil::IsRecoveryClientProcessRunning(int32 Pid)
```

AST · строки 45–48

```
47 Возвращает FPlatformProcess::IsApplicationRunning(Pid) && IsSameExecutable(Pid, FPlatformProcess::GetCurrentProcessId())
```

<a id="sym-137166"></a>

## DisasterRecoveryUtil::IsSessionClientProcessRunning

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 51 · function

```
bool DisasterRecoveryUtil::IsSessionClientProcessRunning(const FDisasterRecoverySession & Session)
```

AST · строки 51–54

```
53 Возвращает Session.ClientProcessId != 0 && IsRecoveryClientProcessRunning(Session.ClientProcessId)
```

<a id="sym-137167"></a>

## DisasterRecoveryUtil::GetSystemMutexName

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 57 · function

```
const TCHAR * DisasterRecoveryUtil::GetSystemMutexName()
```

Возвращает результат TEXT с аргументами "Unreal_DisasterRecovery_4221FF". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает TEXT("Unreal_DisasterRecovery_4221FF")
```

<a id="sym-137168"></a>

## DisasterRecoveryUtil::LoadDisasterRecoveryInfo

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 63 · function

```
bool DisasterRecoveryUtil::LoadDisasterRecoveryInfo(const FString & Pathname,FDisasterRecoveryInfo & OutInfo)
```

AST · строки 63–75

```
65 Если (TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*Pathname)))
67   Объявляет — FJsonStructDeserializerBackend Backend(*FileReader);
68   Вызывает FStructDeserializer::Deserialize(OutInfo, Backend)
70   Вызывает FileReader->Close()
71   Возвращает !FileReader->IsError()
74 Возвращает false
```

<a id="sym-137169"></a>

## DisasterRecoveryUtil::SaveDisasterRecoveryInfo

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 78 · function

```
bool DisasterRecoveryUtil::SaveDisasterRecoveryInfo(const FString & Pathname,const FDisasterRecoveryInfo & InInfo)
```

AST · строки 78–90

```
80 Если (TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*Pathname)))
82   Объявляет — FJsonStructSerializerBackend Backend(*FileWriter, EStructSerializerBackendFlags::Default);
83   Вызывает FStructSerializer::Serialize(InInfo, Backend)
85   Вызывает FileWriter->Close()
86   Возвращает !FileWriter->IsError()
89 Возвращает false
```

<a id="sym-137170"></a>

## DisasterRecoveryUtil::ScopedRecoveryInfoExclusiveUpdater::ScopedRecoveryInfoExclusiveUpdater

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 96 · function

```
DisasterRecoveryUtil::ScopedRecoveryInfoExclusiveUpdater::ScopedRecoveryInfoExclusiveUpdater(const FString & InPathname,uint32 & OutWrittenRevision)
```

AST · строки 96–102

```
97 Инициализирует — : Pathname(InPathname) , WrittenRevision(OutWrittenRevision) , SystemWideMutex(GetSystemMutexName())
101 Вызывает LoadDisasterRecoveryInfo(Pathname, RecoveryInfo)
```

<a id="sym-137171"></a>

## DisasterRecoveryUtil::ScopedRecoveryInfoExclusiveUpdater::~ScopedRecoveryInfoExclusiveUpdater

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 104 · function

```
DisasterRecoveryUtil::ScopedRecoveryInfoExclusiveUpdater::~ScopedRecoveryInfoExclusiveUpdater()
```

AST · строки 104–112

```
106 Если (bAutoSave)
108   Обновляет RecoveryInfo.Revision операцией += с 1
109   Вызывает SaveDisasterRecoveryInfo(Pathname, RecoveryInfo)
110   Записывает в WrittenRevision значение RecoveryInfo.Revision
```

<a id="sym-137172"></a>

## DisasterRecoveryUtil::ScopedRecoveryInfoExclusiveUpdater::Info

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 114 · function

```
FDisasterRecoveryInfo & DisasterRecoveryUtil::ScopedRecoveryInfoExclusiveUpdater::Info()
```

Границы Ctags · строки 114–114

```
114 Возвращает RecoveryInfo
```

<a id="sym-137173"></a>

## DisasterRecoveryUtil::ScopedRecoveryInfoExclusiveUpdater::SetAutoSave

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 115 · function

```
void DisasterRecoveryUtil::ScopedRecoveryInfoExclusiveUpdater::SetAutoSave(bool InAutoSave)
```

Выполняет присваивание bAutoSave из InAutoSave. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–115

```
115 Записывает в bAutoSave значение InAutoSave
```

<a id="sym-137174"></a>

## DisasterRecoveryUtil::GetDisasterRecoveryInfoVersion

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 126 · function

```
uint32 DisasterRecoveryUtil::GetDisasterRecoveryInfoVersion(const FString & InPathname)
```

AST · строки 126–134

```
129 Объявляет — FSystemWideCriticalSection SystemWideMutex(DisasterRecoveryUtil::GetSystemMutexName());
131 Объявляет — FDisasterRecoveryInfo RecoveryInfo;
132 Вызывает LoadDisasterRecoveryInfo(InPathname, RecoveryInfo)
133 Возвращает RecoveryInfo.Revision
```

<a id="sym-137175"></a>

## DisasterRecoveryUtil::MigrateSessionInfoFrom_4_24

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 137 · function

```
void DisasterRecoveryUtil::MigrateSessionInfoFrom_4_24(const FString & OldInfoPathname,FDisasterRecoveryInfo & OutRecoveryInfo)
```

AST · строки 137–210

```
139 Объявляет — auto MigrateSessionsFn = [](const TArray<TSharedPtr<FJsonValue>>& SessionArray, FDisasterRecoveryInfo& OutRecoveryInfo, bool bHistoryList) { for (const TSharedPtr<FJsonValue>& SessionArrayElement : SessionArray) { const TSharedPtr<FJsonObject>* SessionObj = nullptr; if (SessionArrayElement->TryGetObject(SessionObj)) { // All the expected field to extract from the session. FString RepositoryRootDir; FString LastSessionName; bool bAutoRestore = false; const TSharedPtr<FJsonObject>* RepositoryIdObj = nullptr; int32 A, B, C, D; // Guid components. Parsting them as uint32 directly doesn't work... need to read them as int32 and cast them to uint32. bool bAllRequiredFieldPresent = true; bAllRequiredFieldPresent &= (*SessionObj)->TryGetStringField(TEXT("RepositoryRootDir"), RepositoryRootDir); bAllRequiredFieldPresent &= (*SessionObj)->TryGetStringField(TEXT("LastSessionName"), LastSessionName); bAllRequiredFieldPresent &= (*SessionObj)->TryGetBoolField(TEXT("bAutoRestoreLastSession"), bAutoRestore); bAllRequiredFieldPresent &= (*SessionObj)->TryGetObjectField(TEXT("RepositoryId"), RepositoryIdObj); bAllRequiredFieldPresent &= (*RepositoryIdObj)->TryGetNumberField(TEXT("A"), A); bAllRequiredFieldPresent &= (*RepositoryIdObj)->TryGetNumberField(TEXT("B"), B); bAllRequiredFieldPresent &= (*RepositoryIdObj)->TryGetNumberField(TEXT("C"), C); bAllRequiredFieldPresent &= (*RepositoryIdObj)->TryGetNumberField(TEXT("D"), D); if (bAllRequiredFieldPresent) { FDisasterRecoverySession MigratedSession; MigratedSession.RepositoryId = FGuid((uint32)A, (uint32)B, uint32(C), uint32(D)); MigratedSession.RepositoryRootDir = RepositoryRootDir; MigratedSession.SessionName = LastSessionName; if (bAutoRestore && !bHistoryList) { MigratedSession.Flags = static_cast<uint8>(EDisasterRecoverySessionFlags::AbnormalTerminaison); OutRecoveryInfo.ActiveSessions.Add(MoveTemp(MigratedSession)); } else { MigratedSession.Flags = static_cast<uint8>(EDisasterRecoverySessionFlags::Recent); OutRecoveryInfo.RecentSessions.Add(MoveTemp(MigratedSession)); } } } } };
186 Объявляет — TUniquePtr<FArchive> FileAr(IFileManager::Get().CreateFileReader(*OldInfoPathname));
187 Если (FileAr)
189   Объявляет — TSharedPtr<FJsonObject> RootObject = MakeShared<FJsonObject>();
190   Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReaderFactory<TCHAR>::Create(FileAr.Get());
191   Если (FJsonSerializer::Deserialize(Reader, RootObject))
194     Объявляет — const TArray<TSharedPtr<FJsonValue>>* SessionArray = nullptr;
195     Если (RootObject->TryGetArrayField(TEXT("Sessions"), SessionArray))
197       Вызывает MigrateSessionsFn(*SessionArray, OutRecoveryInfo, /*bHistoryList*/false)
201     Объявляет — const TArray<TSharedPtr<FJsonValue>>* SessionHistoryArray = nullptr;
202     Если (RootObject->TryGetArrayField(TEXT("SessionHistory"), SessionHistoryArray))
204       Вызывает MigrateSessionsFn(*SessionHistoryArray, OutRecoveryInfo, /*bHistoryList*/true)
208   Вызывает FileAr->Close()
```

<a id="sym-137176"></a>

## DisasterRecoveryUtil::MigrateSessionInfoFrom_4_24::__anon742b3a260102

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 140 · function

```
DisasterRecoveryUtil::MigrateSessionInfoFrom_4_24::__anon742b3a260102(const TArray<TSharedPtr<FJsonValue>>& SessionArray, FDisasterRecoveryInfo& OutRecoveryInfo, bool bHistoryList)
```

Лямбда AST · строки 140–183

```
139 Захват лямбды — []
141 Перебор — for (const TSharedPtr<FJsonValue>& SessionArrayElement : SessionArray)
143   Объявляет — const TSharedPtr<FJsonObject>* SessionObj = nullptr;
144   Если (SessionArrayElement->TryGetObject(SessionObj))
147     Объявляет — FString RepositoryRootDir;
148     Объявляет — FString LastSessionName;
149     Объявляет — bool bAutoRestore = false;
150     Объявляет — const TSharedPtr<FJsonObject>* RepositoryIdObj = nullptr;
151     Объявляет — int32 A, B, C, D;
153     Объявляет — bool bAllRequiredFieldPresent = true;
154     Обновляет bAllRequiredFieldPresent операцией &= с (*SessionObj)->TryGetStringField(TEXT("RepositoryRootDir"), RepositoryRootDir)
155     Обновляет bAllRequiredFieldPresent операцией &= с (*SessionObj)->TryGetStringField(TEXT("LastSessionName"), LastSessionName)
156     Обновляет bAllRequiredFieldPresent операцией &= с (*SessionObj)->TryGetBoolField(TEXT("bAutoRestoreLastSession"), bAutoRestore)
157     Обновляет bAllRequiredFieldPresent операцией &= с (*SessionObj)->TryGetObjectField(TEXT("RepositoryId"), RepositoryIdObj)
158     Обновляет bAllRequiredFieldPresent операцией &= с (*RepositoryIdObj)->TryGetNumberField(TEXT("A"), A)
159     Обновляет bAllRequiredFieldPresent операцией &= с (*RepositoryIdObj)->TryGetNumberField(TEXT("B"), B)
160     Обновляет bAllRequiredFieldPresent операцией &= с (*RepositoryIdObj)->TryGetNumberField(TEXT("C"), C)
161     Обновляет bAllRequiredFieldPresent операцией &= с (*RepositoryIdObj)->TryGetNumberField(TEXT("D"), D)
163     Если (bAllRequiredFieldPresent)
165       Объявляет — FDisasterRecoverySession MigratedSession;
166       Записывает в MigratedSession.RepositoryId значение FGuid((uint32)A, (uint32)B, uint32(C), uint32(D))
167       Записывает в MigratedSession.RepositoryRootDir значение RepositoryRootDir
168       Записывает в MigratedSession.SessionName значение LastSessionName
170       Если (bAutoRestore && !bHistoryList)
172         Записывает в MigratedSession.Flags значение static_cast<uint8>(EDisasterRecoverySessionFlags::AbnormalTerminaison)
173         Вызывает OutRecoveryInfo.ActiveSessions.Add(MoveTemp(MigratedSession))
175       Иначе
177         Записывает в MigratedSession.Flags значение static_cast<uint8>(EDisasterRecoverySessionFlags::Recent)
178         Вызывает OutRecoveryInfo.RecentSessions.Add(MoveTemp(MigratedSession))
```

<a id="sym-137177"></a>

## FDisasterRecoverySessionManager::FDisasterRecoverySessionManager

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 215 · function

```
FDisasterRecoverySessionManager::FDisasterRecoverySessionManager(const FString & InRole,TSharedPtr<IConcertSyncClient> InSyncClient)
```

AST · строки 215–265

```
216 Инициализирует — : SyncClient(MoveTemp(InSyncClient)) , Role(InRole) , RecoveryInfoPathname(GetDisasterRecoveryInfoPathname())
222 Вызывает SyncClient->GetConcertClient()->StartDiscovery()
225 Вызывает SyncClient->GetConcertClient()->OnSessionStartup().AddRaw(this, &FDisasterRecoverySessionManager::OnRecoverySessionStartup)
226 Вызывает SyncClient->GetConcertClient()->OnSessionShutdown().AddRaw(this, &FDisasterRecoverySessionManager::OnRecoverySessionShutdown)
229 Объявляет — TArray<FGuid> DiscardedRepositoryIds = InitAndRotateSessions();
232 Вызывает UpdateSessionsCache()
234 Объявляет — auto OnServerFoundFn = [this, DiscardedRepositoryIds = MoveTemp(DiscardedRepositoryIds)](const FGuid& InAdminEndpointId) { ServerAdminEndpointId = InAdminEndpointId; // 2- Discard expired sessions. (Disaster recovery stores only one session per repositories) TaskExecutor.Enqueue(MakeShared<FDiscardDisasterRecoveryRepositoriesTask>( [this, DiscardedRepositoryIds]() { return SyncClient->GetConcertClient()->DropSessionRepositories(ServerAdminEndpointId, DiscardedRepositoryIds); }, [this](const TArray<FGuid>& DiscardedRepositoryIds) { OnSessionRepositoriesDiscardedInternal(DiscardedRepositoryIds); }, // Update internal state. [](const FText&){})); // Ignore error, this a maintenance task that can rerun at next launch. };
246 Вызывает TaskExecutor.Enqueue(MakeShared<FLookupDisasterRecoveryServerTask>( SyncClient->GetConcertClient(), SyncClient->GetConcertClient()->GetConfiguration()->DefaultServerURL, MoveTemp(OnServerFoundFn), // Callback invoked when the server is discovered. [](const FText&){}))
252 Ветка препроцессора — #if WITH_EDITOR
253   Если (GIsEditor)
255     Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>("DirectoryWatcher");
256     Объявляет — IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get();
258     Если (DirectoryWatcher)
261       Вызывает DirectoryWatcher->RegisterDirectoryChangedCallback_Handle(GetDisasterRecoveryInfoPath(), IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FDisasterRecoverySessionManager::OnSessionRepositoryFilesModified), DirectoryWatcherHandle)
```

<a id="sym-137178"></a>

## FDisasterRecoverySessionManager::FDisasterRecoverySessionManager::__anon742b3a260202

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 235 · function

```
FDisasterRecoverySessionManager::FDisasterRecoverySessionManager::__anon742b3a260202(const FGuid& InAdminEndpointId)
```

Лямбда AST · строки 235–243

```
234 Захват лямбды — [this, DiscardedRepositoryIds = MoveTemp(DiscardedRepositoryIds)]
236 Записывает в ServerAdminEndpointId значение InAdminEndpointId
239 Вызывает TaskExecutor.Enqueue(MakeShared<FDiscardDisasterRecoveryRepositoriesTask>( [this, DiscardedRepositoryIds]() { return SyncClient->GetConcertClient()->DropSessionRepositories(ServerAdminEndpointId, DiscardedRepositoryIds); }, [this](const TArray<FGuid>& DiscardedRepositoryIds) { OnSessionRepositoriesDiscardedInternal(DiscardedRepositoryIds); }, // Update internal state. [](const FText&){}))
```

<a id="sym-137179"></a>

## FDisasterRecoverySessionManager::FDisasterRecoverySessionManager::__anon742b3a260202::__anon742b3a260302

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 240 · function

```
FDisasterRecoverySessionManager::FDisasterRecoverySessionManager::__anon742b3a260202::__anon742b3a260302()
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — [this, DiscardedRepositoryIds]
240 Возвращает SyncClient->GetConcertClient()->DropSessionRepositories(ServerAdminEndpointId, DiscardedRepositoryIds)
```

<a id="sym-137180"></a>

## FDisasterRecoverySessionManager::FDisasterRecoverySessionManager::__anon742b3a260202::__anon742b3a260402

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 241 · function

```
FDisasterRecoverySessionManager::FDisasterRecoverySessionManager::__anon742b3a260202::__anon742b3a260402(const TArray<FGuid>& DiscardedRepositoryIds)
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — [this]
241 Вызывает OnSessionRepositoriesDiscardedInternal(DiscardedRepositoryIds)
```

<a id="sym-137181"></a>

## FDisasterRecoverySessionManager::FDisasterRecoverySessionManager::__anon742b3a260202::__anon742b3a260502

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 242 · function

```
FDisasterRecoverySessionManager::FDisasterRecoverySessionManager::__anon742b3a260202::__anon742b3a260502(const FText&)
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — []
242 Пустое тело функции.
```

<a id="sym-137182"></a>

## FDisasterRecoverySessionManager::FDisasterRecoverySessionManager::__anon742b3a260602

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 250 · function

```
FDisasterRecoverySessionManager::FDisasterRecoverySessionManager::__anon742b3a260602(const FText&)
```

Лямбда AST · строки 250–250

```
250 Захват лямбды — []
250 Пустое тело функции.
```

<a id="sym-137183"></a>

## FDisasterRecoverySessionManager::~FDisasterRecoverySessionManager

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 267 · function

```
FDisasterRecoverySessionManager::~FDisasterRecoverySessionManager()
```

AST · строки 267–289

```
269 Вызывает LeaveSession()
270 Вызывает SyncClient->GetConcertClient()->StopDiscovery()
272 Ветка препроцессора — #if WITH_EDITOR
273   Если (GIsEditor)
275     Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>("DirectoryWatcher");
276     Объявляет — IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get();
277     Если (DirectoryWatcher)
279       Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(GetSessionRepositoryRootDir(), DirectoryWatcherHandle)
285 Вызывает TaskExecutor.Abort()
287 Вызывает SyncClient->GetConcertClient()->OnSessionStartup().RemoveAll(this)
288 Вызывает SyncClient->GetConcertClient()->OnSessionShutdown().RemoveAll(this)
```

<a id="sym-137184"></a>

## FDisasterRecoverySessionManager::InitAndRotateSessions

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 291 · function

```
TArray<FGuid> FDisasterRecoverySessionManager::InitAndRotateSessions()
```

AST · строки 291–397

```
293 Объявляет — DisasterRecoveryUtil::ScopedRecoveryInfoExclusiveUpdater ScopedRecoveryUpdater(RecoveryInfoPathname, SessionsCacheRevision);
294 Объявляет — FDisasterRecoveryInfo& RecoveryInfo = ScopedRecoveryUpdater.Info();
297 Объявляет — FString OldSessionInfo = GetDisasterRecoveryInfoPath() / TEXT("Sessions.json");
298 Если (IFileManager::Get().FileExists(*OldSessionInfo) && RecoveryInfo.Revision == 0)
300   Вызывает DisasterRecoveryUtil::MigrateSessionInfoFrom_4_24(OldSessionInfo, RecoveryInfo)
301   Вызывает IFileManager::Get().Delete(*OldSessionInfo)
305 Вызывает RecoveryInfo.Clients.RemoveAll([this](const FDisasterRecoveryClientInfo& ClientInfo) { if (!DisasterRecoveryUtil::IsRecoveryClientProcessRunning(ClientInfo.ClientProcessId)) { // Clean up the temporary directory left behind by this client (it can use lot of disk space). FString ClientTempDir = FPaths::ProjectIntermediateDir() / TEXT("Concert") / Role / ClientInfo.ClientAppId.ToString(); // See FConcertClientPaths (inaccessible from here). IFileManager::Get().DeleteDirectory(*ClientTempDir, /*bRequireExists*/false, /*Tree*/true); return true; } return false; // The client is sill running, don't remove it. })
318 Вызывает RecoveryInfo.Clients.Add(FDisasterRecoveryClientInfo{FPlatformProcess::GetCurrentProcessId(), FApp::GetInstanceId()})
319 Записывает в DisasterRecoveryClientCount значение RecoveryInfo.Clients.Num()
322 Объявляет — auto UnmapDeletedRepositoriesFn = [&RecoveryInfo](TArray<FDisasterRecoverySession>& Sessions) { Sessions.RemoveAll([&RecoveryInfo](const FDisasterRecoverySession& Candidate) { FString Pathname = Candidate.RepositoryRootDir / Candidate.RepositoryId.ToString(); if (!IFileManager::Get().DirectoryExists(*Pathname)) { RecoveryInfo.DiscardedRepositoryIds.Add(Candidate.RepositoryId); // So that the server can unmap it too. return true; } return false; }); };
335 Вызывает UnmapDeletedRepositoriesFn(ScopedRecoveryUpdater.Info().ActiveSessions)
336 Вызывает UnmapDeletedRepositoriesFn(ScopedRecoveryUpdater.Info().RecentSessions)
337 Вызывает UnmapDeletedRepositoriesFn(ScopedRecoveryUpdater.Info().ImportedSessions)
340 Вызывает RecoveryInfo.PendingSessions.RemoveAll([&RecoveryInfo](const FDisasterRecoverySession& Pending) { if (!DisasterRecoveryUtil::IsRecoveryClientProcessRunning(Pending.MountedByProcessId)) { RecoveryInfo.DiscardedRepositoryIds.Add(Pending.RepositoryId); return true; } return false; })
351 Перебор — for (FDisasterRecoverySession& Active : RecoveryInfo.ActiveSessions)
353   Вызывает check(!EnumHasAnyFlags(static_cast<EDisasterRecoverySessionFlags>(Active.Flags), EDisasterRecoverySessionFlags::Imported | EDisasterRecoverySessionFlags::Recent))
355   Если (!DisasterRecoveryUtil::IsSessionClientProcessRunning(Active))
357     Записывает в Active.ClientProcessId значение 0
358     Записывает в Active.MountedByProcessId значение 0
359     Обновляет Active.Flags операцией |= с static_cast<uint8>(EDisasterRecoverySessionFlags::AbnormalTerminaison)
364 Объявляет — auto ResetMountedStateFn = [](TArray<FDisasterRecoverySession>& SessionList) { for (FDisasterRecoverySession& Session : SessionList) { check(Session.ClientProcessId == 0); // Only active sessions can be 'in progress'. if (!DisasterRecoveryUtil::IsSessionClientProcessRunning(Session)) { Session.MountedByProcessId = 0; } } };
376 Вызывает ResetMountedStateFn(RecoveryInfo.RecentSessions)
377 Вызывает ResetMountedStateFn(RecoveryInfo.ImportedSessions)
380 Если (DisasterRecoveryClientCount == 1)
382   Объявляет — auto RotateSessionsFn = [](TArray<FDisasterRecoverySession>& SessionList, TArray<FGuid>& DiscardedList, int32 MaxCount) { while (SessionList.Num() > MaxCount) { // Discard the oldest session. (Oldest is at the back of the list). DiscardedList.Add(SessionList.Last().RepositoryId); SessionList.Pop(EAllowShrinking::No); } };
391   Вызывает RotateSessionsFn(RecoveryInfo.RecentSessions, RecoveryInfo.DiscardedRepositoryIds, GetRecentSessionMaxCount())
392   Вызывает RotateSessionsFn(RecoveryInfo.ImportedSessions, RecoveryInfo.DiscardedRepositoryIds, GetImportedSessionMaxCount())
396 Возвращает RecoveryInfo.DiscardedRepositoryIds
```

<a id="sym-137185"></a>

## FDisasterRecoverySessionManager::InitAndRotateSessions::__anon742b3a260702

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 306 · function

```
FDisasterRecoverySessionManager::InitAndRotateSessions::__anon742b3a260702(const FDisasterRecoveryClientInfo& ClientInfo)
```

Лямбда AST · строки 306–315

```
305 Захват лямбды — [this]
307 Если (!DisasterRecoveryUtil::IsRecoveryClientProcessRunning(ClientInfo.ClientProcessId))
310   Объявляет — FString ClientTempDir = FPaths::ProjectIntermediateDir() / TEXT("Concert") / Role / ClientInfo.ClientAppId.ToString();
311   Вызывает IFileManager::Get().DeleteDirectory(*ClientTempDir, /*bRequireExists*/false, /*Tree*/true)
312   Возвращает true
314 Возвращает false
```

<a id="sym-137186"></a>

## FDisasterRecoverySessionManager::InitAndRotateSessions::__anon742b3a260802

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 323 · function

```
FDisasterRecoverySessionManager::InitAndRotateSessions::__anon742b3a260802(TArray<FDisasterRecoverySession>& Sessions)
```

Лямбда AST · строки 323–334

```
322 Захват лямбды — [&RecoveryInfo]
324 Вызывает Sessions.RemoveAll([&RecoveryInfo](const FDisasterRecoverySession& Candidate) { FString Pathname = Candidate.RepositoryRootDir / Candidate.RepositoryId.ToString(); if (!IFileManager::Get().DirectoryExists(*Pathname)) { RecoveryInfo.DiscardedRepositoryIds.Add(Candidate.RepositoryId); // So that the server can unmap it too. return true; } return false; })
```

<a id="sym-137187"></a>

## FDisasterRecoverySessionManager::InitAndRotateSessions::__anon742b3a260802::__anon742b3a260902

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 325 · function

```
FDisasterRecoverySessionManager::InitAndRotateSessions::__anon742b3a260802::__anon742b3a260902(const FDisasterRecoverySession& Candidate)
```

Лямбда AST · строки 325–333

```
324 Захват лямбды — [&RecoveryInfo]
326 Объявляет — FString Pathname = Candidate.RepositoryRootDir / Candidate.RepositoryId.ToString();
327 Если (!IFileManager::Get().DirectoryExists(*Pathname))
329   Вызывает RecoveryInfo.DiscardedRepositoryIds.Add(Candidate.RepositoryId)
330   Возвращает true
332 Возвращает false
```

<a id="sym-137188"></a>

## FDisasterRecoverySessionManager::InitAndRotateSessions::__anon742b3a260a02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 341 · function

```
FDisasterRecoverySessionManager::InitAndRotateSessions::__anon742b3a260a02(const FDisasterRecoverySession& Pending)
```

Лямбда AST · строки 341–348

```
340 Захват лямбды — [&RecoveryInfo]
342 Если (!DisasterRecoveryUtil::IsRecoveryClientProcessRunning(Pending.MountedByProcessId))
344   Вызывает RecoveryInfo.DiscardedRepositoryIds.Add(Pending.RepositoryId)
345   Возвращает true
347 Возвращает false
```

<a id="sym-137189"></a>

## FDisasterRecoverySessionManager::InitAndRotateSessions::__anon742b3a260b02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 365 · function

```
FDisasterRecoverySessionManager::InitAndRotateSessions::__anon742b3a260b02(TArray<FDisasterRecoverySession>& SessionList)
```

Лямбда AST · строки 365–375

```
364 Захват лямбды — []
366 Перебор — for (FDisasterRecoverySession& Session : SessionList)
368   Вызывает check(Session.ClientProcessId == 0)
370   Если (!DisasterRecoveryUtil::IsSessionClientProcessRunning(Session))
372     Записывает в Session.MountedByProcessId значение 0
```

<a id="sym-137190"></a>

## FDisasterRecoverySessionManager::InitAndRotateSessions::__anon742b3a260c02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 383 · function

```
FDisasterRecoverySessionManager::InitAndRotateSessions::__anon742b3a260c02(TArray<FDisasterRecoverySession>& SessionList, TArray<FGuid>& DiscardedList, int32 MaxCount)
```

Лямбда AST · строки 383–390

```
382 Захват лямбды — []
384 Цикл с условием — while (SessionList.Num() > MaxCount)
387   Вызывает DiscardedList.Add(SessionList.Last().RepositoryId)
388   Вызывает SessionList.Pop(EAllowShrinking::No)
```

<a id="sym-137191"></a>

## FDisasterRecoverySessionManager::Refresh

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 399 · function

```
void FDisasterRecoverySessionManager::Refresh()
```

AST · строки 399–441

```
404 Объявляет — auto UpdateCrashedSessionInfoFn = [this](TArray<FDisasterRecoverySession>& SessionListFromDisk) { bool bUpdated = false; for (FDisasterRecoverySession& SessionFromDisk : SessionListFromDisk) { if (SessionFromDisk.IsMounted() && !DisasterRecoveryUtil::IsRecoveryClientProcessRunning(SessionFromDisk.MountedByProcessId)) { SessionFromDisk.ClientProcessId = 0; SessionFromDisk.MountedByProcessId = 0; if (!EnumHasAnyFlags(static_cast<EDisasterRecoverySessionFlags>(SessionFromDisk.Flags), EDisasterRecoverySessionFlags::Recent | EDisasterRecoverySessionFlags::Imported)) // Don't alter the flags of recent/imported sessions. { SessionFromDisk.Flags |= static_cast<uint8>(EDisasterRecoverySessionFlags::AbnormalTerminaison); } bUpdated = true; } } return bUpdated; };
423 Объявляет — bool bSessionUpdated = false;
424 Объявляет — uint32 RevisionBefore;
426 Объявляет — DisasterRecoveryUtil::ScopedRecoveryInfoExclusiveUpdater ScopedRecoveryUpdater(RecoveryInfoPathname, SessionsCacheRevision);
427 Объявляет — FDisasterRecoveryInfo& RecoveryInfo = ScopedRecoveryUpdater.Info();
428 Записывает в RevisionBefore значение RecoveryInfo.Revision
430 Обновляет bSessionUpdated операцией |= с UpdateCrashedSessionInfoFn(RecoveryInfo.ActiveSessions)
431 Обновляет bSessionUpdated операцией |= с UpdateCrashedSessionInfoFn(RecoveryInfo.RecentSessions)
432 Обновляет bSessionUpdated операцией |= с UpdateCrashedSessionInfoFn(RecoveryInfo.ImportedSessions)
434 Вызывает ScopedRecoveryUpdater.SetAutoSave(bSessionUpdated)
437 Если (bSessionUpdated || RevisionBefore != SessionsCacheRevision)
439   Вызывает UpdateSessionsCache()
```

<a id="sym-137192"></a>

## FDisasterRecoverySessionManager::Refresh::__anon742b3a260d02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 405 · function

```
FDisasterRecoverySessionManager::Refresh::__anon742b3a260d02(TArray<FDisasterRecoverySession>& SessionListFromDisk)
```

Лямбда AST · строки 405–421

```
404 Захват лямбды — [this]
406 Объявляет — bool bUpdated = false;
407 Перебор — for (FDisasterRecoverySession& SessionFromDisk : SessionListFromDisk)
409   Если (SessionFromDisk.IsMounted() && !DisasterRecoveryUtil::IsRecoveryClientProcessRunning(SessionFromDisk.MountedByProcessId))
411     Записывает в SessionFromDisk.ClientProcessId значение 0
412     Записывает в SessionFromDisk.MountedByProcessId значение 0
413     Если (!EnumHasAnyFlags(static_cast<EDisasterRecoverySessionFlags>(SessionFromDisk.Flags), EDisasterRecoverySessionFlags::Recent | EDisasterRecoverySessionFlags::Imported))
415       Обновляет SessionFromDisk.Flags операцией |= с static_cast<uint8>(EDisasterRecoverySessionFlags::AbnormalTerminaison)
417     Записывает в bUpdated значение true
420 Возвращает bUpdated
```

<a id="sym-137193"></a>

## FDisasterRecoverySessionManager::UpdateSessionsCache

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 443 · function

```
void FDisasterRecoverySessionManager::UpdateSessionsCache()
```

AST · строки 443–506

```
445 Объявляет — FDisasterRecoveryInfo RecoveryInfo;
448 Объявляет — FSystemWideCriticalSection SystemWideMutex(DisasterRecoveryUtil::GetSystemMutexName());
451 Вызывает DisasterRecoveryUtil::LoadDisasterRecoveryInfo(RecoveryInfoPathname, RecoveryInfo)
452 Записывает в SessionsCacheRevision значение RecoveryInfo.Revision
456 Объявляет — TArray<TSharedRef<FDisasterRecoverySession>> RemovedList;
457 Вызывает SessionsCache.RemoveAll([this, &RecoveryInfo, &RemovedList](const TSharedRef<FDisasterRecoverySession>& RemoveCandidate) { if (FDisasterRecoverySession* Active = RecoveryInfo.ActiveSessions.FindByPredicate([&RemoveCandidate](const FDisasterRecoverySession& MatchCandidate) { return MatchCandidate.RepositoryId == RemoveCandidate->RepositoryId; })) { return false; } else if (FDisasterRecoverySession* Recent = RecoveryInfo.RecentSessions.FindByPredicate([&RemoveCandidate](const FDisasterRecoverySession& MatchCandidate) { return MatchCandidate.RepositoryId == RemoveCandidate->RepositoryId; })) { return false; } else if (FDisasterRecoverySession* Imported = RecoveryInfo.ImportedSessions.FindByPredicate([&RemoveCandidate](const FDisasterRecoverySession& MatchCandidate) { return MatchCandidate.RepositoryId == RemoveCandidate->RepositoryId; })) { return false; } RemovedList.Add(RemoveCandidate); return true; // Remove it. })
477 Перебор — for (const TSharedRef<FDisasterRecoverySession>& Removed : RemovedList)
479   Вызывает OnSessionRemoved().Broadcast(Removed->RepositoryId)
483 Объявляет — auto UpdateSessionCacheFn = [this](const TArray<FDisasterRecoverySession>& ListFromDisk) { for (const FDisasterRecoverySession& SessionFromFile : ListFromDisk) { if (TSharedRef<FDisasterRecoverySession>* SessionFromCache = SessionsCache.FindByPredicate([&SessionFromFile](const TSharedRef<FDisasterRecoverySession>& Candidate) { return Candidate->RepositoryId == SessionFromFile.RepositoryId; })) { if (**SessionFromCache != SessionFromFile) // Session was updated? { **SessionFromCache = SessionFromFile; // Update the cached value. OnSessionUpdated().Broadcast(*SessionFromCache); } } else // Discovered a new session. { OnSessionAdded().Broadcast(SessionsCache.Add_GetRef(MakeShared<FDisasterRecoverySession>(SessionFromFile))); } } };
503 Вызывает UpdateSessionCacheFn(RecoveryInfo.ActiveSessions)
504 Вызывает UpdateSessionCacheFn(RecoveryInfo.RecentSessions)
505 Вызывает UpdateSessionCacheFn(RecoveryInfo.ImportedSessions)
```

<a id="sym-137194"></a>

## FDisasterRecoverySessionManager::UpdateSessionsCache::__anon742b3a260e02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 458 · function

```
FDisasterRecoverySessionManager::UpdateSessionsCache::__anon742b3a260e02(const TSharedRef<FDisasterRecoverySession>& RemoveCandidate)
```

Лямбда AST · строки 458–474

```
457 Захват лямбды — [this, &RecoveryInfo, &RemovedList]
459 Если (FDisasterRecoverySession* Active = RecoveryInfo.ActiveSessions.FindByPredicate([&RemoveCandidate](const FDisasterRecoverySession& MatchCandidate) { return MatchCandidate.RepositoryId == RemoveCandidate->RepositoryId; }))
461   Возвращает false
463 Иначе
463   Если (FDisasterRecoverySession* Recent = RecoveryInfo.RecentSessions.FindByPredicate([&RemoveCandidate](const FDisasterRecoverySession& MatchCandidate) { return MatchCandidate.RepositoryId == RemoveCandidate->RepositoryId; }))
465     Возвращает false
467   Иначе
467     Если (FDisasterRecoverySession* Imported = RecoveryInfo.ImportedSessions.FindByPredicate([&RemoveCandidate](const FDisasterRecoverySession& MatchCandidate) { return MatchCandidate.RepositoryId == RemoveCandidate->RepositoryId; }))
469       Возвращает false
472 Вызывает RemovedList.Add(RemoveCandidate)
473 Возвращает true
```

<a id="sym-137195"></a>

## FDisasterRecoverySessionManager::UpdateSessionsCache::__anon742b3a260e02::__anon742b3a260f02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 459 · function

```
FDisasterRecoverySessionManager::UpdateSessionsCache::__anon742b3a260e02::__anon742b3a260f02(const FDisasterRecoverySession& MatchCandidate)
```

Лямбда AST · строки 459–459

```
459 Захват лямбды — [&RemoveCandidate]
459 Возвращает MatchCandidate.RepositoryId == RemoveCandidate->RepositoryId
```

<a id="sym-137196"></a>

## FDisasterRecoverySessionManager::UpdateSessionsCache::__anon742b3a260e02::__anon742b3a261002

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 463 · function

```
FDisasterRecoverySessionManager::UpdateSessionsCache::__anon742b3a260e02::__anon742b3a261002(const FDisasterRecoverySession& MatchCandidate)
```

Лямбда AST · строки 463–463

```
463 Захват лямбды — [&RemoveCandidate]
463 Возвращает MatchCandidate.RepositoryId == RemoveCandidate->RepositoryId
```

<a id="sym-137197"></a>

## FDisasterRecoverySessionManager::UpdateSessionsCache::__anon742b3a260e02::__anon742b3a261102

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 467 · function

```
FDisasterRecoverySessionManager::UpdateSessionsCache::__anon742b3a260e02::__anon742b3a261102(const FDisasterRecoverySession& MatchCandidate)
```

Лямбда AST · строки 467–467

```
467 Захват лямбды — [&RemoveCandidate]
467 Возвращает MatchCandidate.RepositoryId == RemoveCandidate->RepositoryId
```

<a id="sym-137198"></a>

## FDisasterRecoverySessionManager::UpdateSessionsCache::__anon742b3a261202

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 484 · function

```
FDisasterRecoverySessionManager::UpdateSessionsCache::__anon742b3a261202(const TArray<FDisasterRecoverySession>& ListFromDisk)
```

Лямбда AST · строки 484–500

```
483 Захват лямбды — [this]
485 Перебор — for (const FDisasterRecoverySession& SessionFromFile : ListFromDisk)
487   Если (TSharedRef<FDisasterRecoverySession>* SessionFromCache = SessionsCache.FindByPredicate([&SessionFromFile](const TSharedRef<FDisasterRecoverySession>& Candidate) { return Candidate->RepositoryId == SessionFromFile.RepositoryId; }))
489     Если (**SessionFromCache != SessionFromFile)
491       Записывает в **SessionFromCache значение SessionFromFile
492       Вызывает OnSessionUpdated().Broadcast(*SessionFromCache)
495   Иначе
497     Вызывает OnSessionAdded().Broadcast(SessionsCache.Add_GetRef(MakeShared<FDisasterRecoverySession>(SessionFromFile)))
```

<a id="sym-137199"></a>

## FDisasterRecoverySessionManager::UpdateSessionsCache::__anon742b3a261202::__anon742b3a261302

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 487 · function

```
FDisasterRecoverySessionManager::UpdateSessionsCache::__anon742b3a261202::__anon742b3a261302(const TSharedRef<FDisasterRecoverySession>& Candidate)
```

Лямбда AST · строки 487–487

```
487 Захват лямбды — [&SessionFromFile]
487 Возвращает Candidate->RepositoryId == SessionFromFile.RepositoryId
```

<a id="sym-137200"></a>

## FDisasterRecoverySessionManager::HasRecoverableCandidates

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 508 · function

```
TFuture<bool> FDisasterRecoverySessionManager::HasRecoverableCandidates()
```

AST · строки 508–558

```
510 Объявляет — TSharedPtr<TPromise<bool>> Promise = MakeShared<TPromise<bool>>();
512 Объявляет — auto OnErrorFn = [Promise](const FText& ErrorMsg) { // If an error occurred during the process log it, something is likely wrong with the implementation, returning a 'no candidate found' is the best return value in this case. UE_LOGF(LogDisasterRecovery, Error, "Unexpected error occurred when looking for recoverable candidate. Error: %ls", *ErrorMsg.ToString()); Promise->SetValue(false); };
519 Объявляет — auto OnCandidateSearchResultFn = [this, Promise](TSharedPtr<FDisasterRecoverySession> Candidate) { Promise->SetValue(Candidate != nullptr); };
525 Объявляет — const bool bIgnoreDebuggerFlag = false;
526 Объявляет — TArray<TSharedPtr<FDisasterRecoverySession>> Candidates;
527 Перебор — for (const TSharedPtr<FDisasterRecoverySession> Candidate : SessionsCache)
529   Если (Candidate->WasDebuggerAttached() && !bIgnoreDebuggerFlag)
531     Переходит к следующей итерации — continue;
536   Если (Candidate->IsUnreviewedCrash() || (Candidate->IsLive() && Candidate->ClientProcessId != FPlatformProcess::GetCurrentProcessId()))
538     Вызывает Candidates.Add(Candidate)
542 Если (Candidates.Num() == 0)
544   Вызывает OnCandidateSearchResultFn(nullptr)
546 Иначе
549   Вызывает TaskExecutor.Enqueue(MakeShared<FFindRecoverableDisasterRecoverySessionTask>( SyncClient->GetConcertClient(), [this]() { return ServerAdminEndpointId; }, // As a function in case this task is enqueue before the server was found. Candidates, OnCandidateSearchResultFn, OnErrorFn))
557 Возвращает Promise->GetFuture()
```

<a id="sym-137201"></a>

## FDisasterRecoverySessionManager::HasRecoverableCandidates::__anon742b3a261402

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 513 · function

```
FDisasterRecoverySessionManager::HasRecoverableCandidates::__anon742b3a261402(const FText& ErrorMsg)
```

Лямбда AST · строки 513–517

```
512 Захват лямбды — [Promise]
515 Вызывает UE_LOGF(LogDisasterRecovery, Error, "Unexpected error occurred when looking for recoverable candidate. Error: %ls", *ErrorMsg.ToString())
516 Вызывает Promise->SetValue(false)
```

<a id="sym-137202"></a>

## FDisasterRecoverySessionManager::HasRecoverableCandidates::__anon742b3a261502

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 520 · function

```
FDisasterRecoverySessionManager::HasRecoverableCandidates::__anon742b3a261502(TSharedPtr<FDisasterRecoverySession> Candidate)
```

Лямбда AST · строки 520–522

```
519 Захват лямбды — [this, Promise]
521 Вызывает Promise->SetValue(Candidate != nullptr)
```

<a id="sym-137203"></a>

## FDisasterRecoverySessionManager::HasRecoverableCandidates::__anon742b3a261602

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 551 · function

```
FDisasterRecoverySessionManager::HasRecoverableCandidates::__anon742b3a261602()
```

Лямбда AST · строки 551–551

```
551 Захват лямбды — [this]
551 Возвращает ServerAdminEndpointId
```

<a id="sym-137204"></a>

## FDisasterRecoverySessionManager::LoadSession

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 560 · function

```
TFuture<TVariant<TSharedPtr<FConcertActivityStream>,FText>> FDisasterRecoverySessionManager::LoadSession(TSharedRef<FDisasterRecoverySession> Session)
```

AST · строки 560–602

```
562 Объявляет — TSharedPtr<TPromise<TVariant<TSharedPtr<FConcertActivityStream>, FText>>> Promise = MakeShared<TPromise<TVariant<TSharedPtr<FConcertActivityStream>, FText>>>();
564 Объявляет — auto OnErrorFn = [Promise](const FText& ErrorMsg) { Promise->EmplaceValue(TInPlaceType<FText>(), ErrorMsg); // Could not load the session activities. };
569 Объявляет — auto OnSessionIdLookupResultFn = [this, OnErrorFn, Session, Promise](const FGuid& ResultSessionId) { if (!ResultSessionId.IsValid()) // Not found? { OnSessionNotFoundInternal(Session->RepositoryId); // The session was likely deleted. Mark it to be discarded to be cleaned up at the next start up. OnErrorFn(LOCTEXT("SessionNotFound", "Session not found.")); return; // 3b - No session. } // 3a- Return the activity stream on the session. TSharedPtr<FConcertActivityStream> ActivityStream = MakeShared<FConcertActivityStream>(SyncClient->GetConcertClient(), ServerAdminEndpointId, ResultSessionId, /*bInIncludeActivityDetails*/true); return Promise->EmplaceValue(TInPlaceType<TSharedPtr<FConcertActivityStream>>(), ActivityStream); };
583 Объявляет — auto OnRepositoryMountedFn = [this, Session, OnErrorFn, OnSessionIdLookupResultFn]() { OnSessionRepositoryMountedInternal(Session->RepositoryId); // Update internal state. // 2- Find the session by name and retrieve its ID. TaskExecutor.Enqueue(MakeShared<FLookupDisasterRecoverySessionIdTask>( [this](){ return SyncClient->GetConcertClient()->GetServerSessions(ServerAdminEndpointId); }, Session->SessionName, OnSessionIdLookupResultFn, OnErrorFn)); };
596 Вызывает TaskExecutor.Enqueue(MakeShared<FMountDisasterRecoverySessionRepositoryTask>( [this, Session]() { return SyncClient->GetConcertClient()->MountSessionRepository(ServerAdminEndpointId, Session->RepositoryRootDir, Session->RepositoryId, /*bCreateIfNotExist*/true, /*bAsDefault*/false); }, OnRepositoryMountedFn, OnErrorFn))
601 Возвращает Promise->GetFuture()
```

<a id="sym-137205"></a>

## FDisasterRecoverySessionManager::LoadSession::__anon742b3a261702

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 565 · function

```
FDisasterRecoverySessionManager::LoadSession::__anon742b3a261702(const FText& ErrorMsg)
```

Лямбда AST · строки 565–567

```
564 Захват лямбды — [Promise]
566 Вызывает Promise->EmplaceValue(TInPlaceType<FText>(), ErrorMsg)
```

<a id="sym-137206"></a>

## FDisasterRecoverySessionManager::LoadSession::__anon742b3a261802

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 570 · function

```
FDisasterRecoverySessionManager::LoadSession::__anon742b3a261802(const FGuid& ResultSessionId)
```

Лямбда AST · строки 570–581

```
569 Захват лямбды — [this, OnErrorFn, Session, Promise]
571 Если (!ResultSessionId.IsValid())
573   Вызывает OnSessionNotFoundInternal(Session->RepositoryId)
574   Вызывает OnErrorFn(LOCTEXT("SessionNotFound", "Session not found."))
575   Завершает вызов без значения
579 Объявляет — TSharedPtr<FConcertActivityStream> ActivityStream = MakeShared<FConcertActivityStream>(SyncClient->GetConcertClient(), ServerAdminEndpointId, ResultSessionId, /*bInIncludeActivityDetails*/true);
580 Возвращает Promise->EmplaceValue(TInPlaceType<TSharedPtr<FConcertActivityStream>>(), ActivityStream)
```

<a id="sym-137207"></a>

## FDisasterRecoverySessionManager::LoadSession::__anon742b3a261902

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 584 · function

```
FDisasterRecoverySessionManager::LoadSession::__anon742b3a261902()
```

Лямбда AST · строки 584–593

```
583 Захват лямбды — [this, Session, OnErrorFn, OnSessionIdLookupResultFn]
585 Вызывает OnSessionRepositoryMountedInternal(Session->RepositoryId)
588 Вызывает TaskExecutor.Enqueue(MakeShared<FLookupDisasterRecoverySessionIdTask>( [this](){ return SyncClient->GetConcertClient()->GetServerSessions(ServerAdminEndpointId); }, Session->SessionName, OnSessionIdLookupResultFn, OnErrorFn))
```

<a id="sym-137208"></a>

## FDisasterRecoverySessionManager::LoadSession::__anon742b3a261902::__anon742b3a261a02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 589 · function

```
FDisasterRecoverySessionManager::LoadSession::__anon742b3a261902::__anon742b3a261a02()
```

Лямбда AST · строки 589–589

```
589 Захват лямбды — [this]
589 Возвращает SyncClient->GetConcertClient()->GetServerSessions(ServerAdminEndpointId)
```

<a id="sym-137209"></a>

## FDisasterRecoverySessionManager::LoadSession::__anon742b3a261b02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 597 · function

```
FDisasterRecoverySessionManager::LoadSession::__anon742b3a261b02()
```

Лямбда AST · строки 597–597

```
597 Захват лямбды — [this, Session]
597 Возвращает SyncClient->GetConcertClient()->MountSessionRepository(ServerAdminEndpointId, Session->RepositoryRootDir, Session->RepositoryId, /*bCreateIfNotExist*/true, /*bAsDefault*/false)
```

<a id="sym-137210"></a>

## FDisasterRecoverySessionManager::ImportSession

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 604 · function

```
TVariant<TSharedPtr<FDisasterRecoverySession>,FText> FDisasterRecoverySessionManager::ImportSession(const FString & SessionInfoPathname)
```

AST · строки 604–698

```
606 Объявляет — static const FString SessionInfoFilename = TEXT("SessionInfo.json");
607 Объявляет — static const FString SessionDatabaseFilename = TEXT("Session.db");
608 Объявляет — static const FString SessionDatabaseWalFilename = TEXT("Session.db-wal");
612 Объявляет — FText ErrorMsg;
613 Объявляет — TSharedPtr<FDisasterRecoverySession> ImportedSession;
616 Объявляет — FConcertSessionInfo SessionInfo;
617 Объявляет — TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*SessionInfoPathname));
618 Если (FileReader)
620   Объявляет — FJsonStructDeserializerBackend Backend(*FileReader);
621   Вызывает FStructDeserializer::Deserialize(SessionInfo, Backend)
622   Вызывает FileReader->Close()
626 Объявляет — FString SessionDatabaseSrcPathname = FPaths::GetPath(SessionInfoPathname) / SessionDatabaseFilename;
627 Объявляет — FString SessionDatabaseWalSrcPathname = FPaths::GetPath(SessionInfoPathname) / SessionDatabaseWalFilename;
629 Если (SessionInfo.SessionName.IsEmpty())
631   Записывает в ErrorMsg значение FText::Format(LOCTEXT("InvalidSessionName", "Could not parse the session name from '{0}'."), FText::AsCultureInvariant(SessionInfoPathname))
633 Иначе
633   Если (!SessionInfo.SessionId.IsValid())
635     Записывает в ErrorMsg значение FText::Format(LOCTEXT("InvalidSessionId", "Could not parse the session ID from '{0}'."), FText::AsCultureInvariant(SessionInfoPathname))
637   Иначе
637     Если (!IFileManager::Get().FileExists(*SessionDatabaseSrcPathname))
639       Записывает в ErrorMsg значение FText::Format(LOCTEXT("ActivityDatabaseNotFound", "Could not find '{0}' in '{1}'."), FText::AsCultureInvariant(SessionDatabaseFilename), FText::AsCultureInvariant(FPaths::GetPath(SessionInfoPathname)))
641     Иначе
643       Записывает в ImportedSession значение MakeShared<FDisasterRecoverySession>()
644       Записывает в ImportedSession->Flags значение static_cast<uint8>(EDisasterRecoverySessionFlags::Imported)
645       Записывает в ImportedSession->SessionName значение SessionInfo.SessionName
646       Записывает в ImportedSession->RepositoryId значение FGuid::NewGuid()
647       Записывает в ImportedSession->RepositoryRootDir значение GetSessionRepositoryRootDir()
650       Объявляет — const FString RepositoryDir = ImportedSession->RepositoryRootDir / ImportedSession->RepositoryId.ToString();
651       Объявляет — const FString SessionDir = RepositoryDir / TEXT("Archive") / SessionInfo.SessionId.ToString();
654       Если (IFileManager::Get().MakeDirectory(*SessionDir, /*Tree*/true))
657         Объявляет — FString SessionInfoDestPathname = SessionDir / SessionInfoFilename;
658         Объявляет — FString SessionDatabaseDestPathname = SessionDir / SessionDatabaseFilename;
659         Объявляет — FString SessionDatabaseWalDestPathname = SessionDir / SessionDatabaseWalFilename;
660         Если (IFileManager::Get().Copy(*SessionInfoDestPathname, *SessionInfoPathname) != COPY_OK)
662           Записывает в ErrorMsg значение FText::Format(LOCTEXT("FailedToCopySessionInfo", "Failed to copy '{0}' to '{1}'."), FText::AsCultureInvariant(SessionInfoPathname), FText::AsCultureInvariant(SessionDir))
663           Вызывает ImportedSession.Reset()
665         Иначе
665           Если (IFileManager::Get().Copy(*SessionDatabaseDestPathname, *SessionDatabaseSrcPathname) != COPY_OK)
667             Записывает в ErrorMsg значение FText::Format(LOCTEXT("FailedToCopySessionDB", "Failed to copy '{0}' to '{1}'."), FText::AsCultureInvariant(SessionDatabaseSrcPathname), FText::AsCultureInvariant(SessionDir))
668             Вызывает ImportedSession.Reset()
670           Иначе
670             Если (IFileManager::Get().FileExists(*SessionDatabaseWalSrcPathname) && IFileManager::Get().Copy(*SessionDatabaseWalDestPathname, *SessionDatabaseWalSrcPathname) != COPY_OK)
672               Записывает в ErrorMsg значение FText::Format(LOCTEXT("FailedToCopySessionDBWal", "Failed to copy '{0}' to '{1}'."), FText::AsCultureInvariant(SessionDatabaseWalSrcPathname), FText::AsCultureInvariant(SessionDir))
673               Вызывает ImportedSession.Reset()
675             Иначе
679               Вызывает OnSessionImportedInternal(ImportedSession.ToSharedRef())
682       Иначе
684         Записывает в ErrorMsg значение FText::Format(LOCTEXT("FailedToCreateImportDir", "Failed to create import directory {0}."), FText::AsCultureInvariant(SessionDir))
688 Объявляет — TVariant<TSharedPtr<FDisasterRecoverySession>, FText> Result;
689 Если (ErrorMsg.IsEmpty() && ImportedSession)
691   Вызывает Result.Set<TSharedPtr<FDisasterRecoverySession>>(ImportedSession)
693 Иначе
695   Вызывает Result.Set<FText>(ErrorMsg)
697 Возвращает Result
```

<a id="sym-137211"></a>

## FDisasterRecoverySessionManager::DiscardSession

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 700 · function

```
TFuture<TPair<bool,FText>> FDisasterRecoverySessionManager::DiscardSession(const FDisasterRecoverySession & Session)
```

Возвращает результат DiscardRepositories с аргументами TArray<FGuid>{ Session.RepositoryId }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 700–704

```
703 Возвращает DiscardRepositories(TArray<FGuid>{ Session.RepositoryId })
```

<a id="sym-137212"></a>

## FDisasterRecoverySessionManager::DiscardRepositories

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 706 · function

```
TFuture<TPair<bool,FText>> FDisasterRecoverySessionManager::DiscardRepositories(TArray<FGuid> RepositoryIds)
```

AST · строки 706–729

```
708 Объявляет — TSharedPtr<TPromise<TPair<bool, FText>>> Promise = MakeShared<TPromise<TPair<bool, FText>>>();
710 Объявляет — auto OnSessionsDiscardedFn = [this, Promise](const TArray<FGuid>& DiscardedRepositoryIds) { // 2- Update the local states OnSessionRepositoriesDiscardedInternal(DiscardedRepositoryIds); // Update internal state. Promise->SetValue(MakeTuple(true, FText())); };
717 Объявляет — auto OnErrorFn = [Promise](const FText& ErrorMsg) { Promise->SetValue(MakeTuple(false, ErrorMsg)); };
723 Вызывает TaskExecutor.Enqueue(MakeShared<FDiscardDisasterRecoveryRepositoriesTask>( [this, RepositoryIds = MoveTemp(RepositoryIds)]() { return SyncClient->GetConcertClient()->DropSessionRepositories(ServerAdminEndpointId, RepositoryIds); }, OnSessionsDiscardedFn, OnErrorFn))
728 Возвращает Promise->GetFuture()
```

<a id="sym-137213"></a>

## FDisasterRecoverySessionManager::DiscardRepositories::__anon742b3a261c02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 711 · function

```
FDisasterRecoverySessionManager::DiscardRepositories::__anon742b3a261c02(const TArray<FGuid>& DiscardedRepositoryIds)
```

Лямбда AST · строки 711–715

```
710 Захват лямбды — [this, Promise]
713 Вызывает OnSessionRepositoriesDiscardedInternal(DiscardedRepositoryIds)
714 Вызывает Promise->SetValue(MakeTuple(true, FText()))
```

<a id="sym-137214"></a>

## FDisasterRecoverySessionManager::DiscardRepositories::__anon742b3a261d02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 718 · function

```
FDisasterRecoverySessionManager::DiscardRepositories::__anon742b3a261d02(const FText& ErrorMsg)
```

Лямбда AST · строки 718–720

```
717 Захват лямбды — [Promise]
719 Вызывает Promise->SetValue(MakeTuple(false, ErrorMsg))
```

<a id="sym-137215"></a>

## FDisasterRecoverySessionManager::DiscardRepositories::__anon742b3a261e02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 724 · function

```
FDisasterRecoverySessionManager::DiscardRepositories::__anon742b3a261e02()
```

Лямбда AST · строки 724–724

```
724 Захват лямбды — [this, RepositoryIds = MoveTemp(RepositoryIds)]
724 Возвращает SyncClient->GetConcertClient()->DropSessionRepositories(ServerAdminEndpointId, RepositoryIds)
```

<a id="sym-137216"></a>

## FDisasterRecoverySessionManager::CreateAndJoinSession

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 731 · function

```
TFuture<TPair<bool,FText>> FDisasterRecoverySessionManager::CreateAndJoinSession()
```

AST · строки 731–810

```
734 Если (HasInProgressSession())
736   Возвращает MakeFulfilledPromise<TPair<bool, FText>>(MakeTuple(false, LOCTEXT("FailedToCreateAndJoin", "Failed to create the session. Another session is already in progress"))).GetFuture()
739 Объявляет — TSharedPtr<TPromise<TPair<bool, FText>>> Promise = MakeShared<TPromise<TPair<bool, FText>>>();
740 Объявляет — FString SessionName = RecoveryService::MakeSessionName();
741 Объявляет — FGuid RepositoryId = FGuid::NewGuid();
744 Записывает в CurrentSessionRepositoryId значение RepositoryId
745 Записывает в CurrentSessionName значение SessionName
747 Объявляет — auto OnErrorFn = [this, Promise, RepositoryId](const FText& ErrorMsg) { if (RepositoryId == CurrentSessionRepositoryId) // Wasn't aborted. { CurrentSessionRepositoryId.Invalidate(); CurrentSessionName.Reset(); Promise->SetValue(MakeTuple(false, ErrorMsg)); } else // Failed, but was aborted first. { UE_LOGF(LogDisasterRecovery, Verbose, "CreateAndJoinSession Aborted (OnErrorFn). RepositoryID: %ls", *RepositoryId.ToString()); Promise->SetValue(MakeTuple(false, DisasterRecoveryUtil::GetOperationAbortedMessage())); } };
762 Объявляет — auto OnSessionJoinedFn = [this, Promise, RepositoryId]() { // Note: OnRecoverySessionStartup() is expected to be called first and should have processed the new session. if (RepositoryId == CurrentSessionRepositoryId) // Wasn't aborted. { Promise->SetValue(MakeTuple(true, FText())); } else // Was aborted while creating/joining. { UE_LOGF(LogDisasterRecovery, Verbose, "CreateAndJoinSession Aborted (OnSessionJoinedFn). RepositoryID: %ls", *RepositoryId.ToString()); Promise->SetValue(MakeTuple(false, DisasterRecoveryUtil::GetOperationAbortedMessage())); } };
776 Объявляет — auto OnRepositoryMountedFn = [this, Promise, SessionName, RepositoryId, OnSessionJoinedFn, OnErrorFn]() { OnSessionRepositoryMountedInternal(RepositoryId); // Update internal state. if (RepositoryId != CurrentSessionRepositoryId) // Aborted? { UE_LOGF(LogDisasterRecovery, Verbose, "CreateAndJoinSession Aborted (OnRepositoryMountedFn). RepositoryID: %ls", *RepositoryId.ToString()); Promise->SetValue(MakeTuple(false, DisasterRecoveryUtil::GetOperationAbortedMessage())); return; } // Create and join the session. FConcertCreateSessionArgs CreateArgs; IConcertClientRef Client = SyncClient->GetConcertClient(); const UConcertClientConfig* ClientConfig = Client->GetConfiguration(); CreateArgs.SessionName = SessionName; CreateArgs.ArchiveNameOverride = SessionName; // 2- Create and join a new session. TaskExecutor.Enqueue(MakeShared<FCreateAndJoinDisasterRecoverySessionTask>( [this, CreateArgs = MoveTemp(CreateArgs)](){ return SyncClient->GetConcertClient()->CreateSession(ServerAdminEndpointId, CreateArgs); }, SyncClient, SessionName, OnSessionJoinedFn, OnErrorFn)); };
804 Вызывает TaskExecutor.Enqueue(MakeShared<FMountDisasterRecoverySessionRepositoryTask>( [this]() { return SyncClient->GetConcertClient()->MountSessionRepository(ServerAdminEndpointId, GetSessionRepositoryRootDir(), CurrentSessionRepositoryId, /*bCreateIfNotExist*/true, /*bAsDefault*/true); }, OnRepositoryMountedFn, OnErrorFn))
809 Возвращает Promise->GetFuture()
```

<a id="sym-137217"></a>

## FDisasterRecoverySessionManager::CreateAndJoinSession::__anon742b3a261f02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 748 · function

```
FDisasterRecoverySessionManager::CreateAndJoinSession::__anon742b3a261f02(const FText& ErrorMsg)
```

Лямбда AST · строки 748–760

```
747 Захват лямбды — [this, Promise, RepositoryId]
749 Если (RepositoryId == CurrentSessionRepositoryId)
751   Вызывает CurrentSessionRepositoryId.Invalidate()
752   Вызывает CurrentSessionName.Reset()
753   Вызывает Promise->SetValue(MakeTuple(false, ErrorMsg))
755 Иначе
757   Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "CreateAndJoinSession Aborted (OnErrorFn). RepositoryID: %ls", *RepositoryId.ToString())
758   Вызывает Promise->SetValue(MakeTuple(false, DisasterRecoveryUtil::GetOperationAbortedMessage()))
```

<a id="sym-137218"></a>

## FDisasterRecoverySessionManager::CreateAndJoinSession::__anon742b3a262002

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 763 · function

```
FDisasterRecoverySessionManager::CreateAndJoinSession::__anon742b3a262002()
```

Лямбда AST · строки 763–774

```
762 Захват лямбды — [this, Promise, RepositoryId]
765 Если (RepositoryId == CurrentSessionRepositoryId)
767   Вызывает Promise->SetValue(MakeTuple(true, FText()))
769 Иначе
771   Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "CreateAndJoinSession Aborted (OnSessionJoinedFn). RepositoryID: %ls", *RepositoryId.ToString())
772   Вызывает Promise->SetValue(MakeTuple(false, DisasterRecoveryUtil::GetOperationAbortedMessage()))
```

<a id="sym-137219"></a>

## FDisasterRecoverySessionManager::CreateAndJoinSession::__anon742b3a262102

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 777 · function

```
FDisasterRecoverySessionManager::CreateAndJoinSession::__anon742b3a262102()
```

Лямбда AST · строки 777–801

```
776 Захват лямбды — [this, Promise, SessionName, RepositoryId, OnSessionJoinedFn, OnErrorFn]
778 Вызывает OnSessionRepositoryMountedInternal(RepositoryId)
780 Если (RepositoryId != CurrentSessionRepositoryId)
782   Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "CreateAndJoinSession Aborted (OnRepositoryMountedFn). RepositoryID: %ls", *RepositoryId.ToString())
783   Вызывает Promise->SetValue(MakeTuple(false, DisasterRecoveryUtil::GetOperationAbortedMessage()))
784   Завершает вызов без значения
788 Объявляет — FConcertCreateSessionArgs CreateArgs;
789 Объявляет — IConcertClientRef Client = SyncClient->GetConcertClient();
790 Объявляет — const UConcertClientConfig* ClientConfig = Client->GetConfiguration();
791 Записывает в CreateArgs.SessionName значение SessionName
792 Записывает в CreateArgs.ArchiveNameOverride значение SessionName
795 Вызывает TaskExecutor.Enqueue(MakeShared<FCreateAndJoinDisasterRecoverySessionTask>( [this, CreateArgs = MoveTemp(CreateArgs)](){ return SyncClient->GetConcertClient()->CreateSession(ServerAdminEndpointId, CreateArgs); }, SyncClient, SessionName, OnSessionJoinedFn, OnErrorFn))
```

<a id="sym-137220"></a>

## FDisasterRecoverySessionManager::CreateAndJoinSession::__anon742b3a262102::__anon742b3a262202

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 796 · function

```
FDisasterRecoverySessionManager::CreateAndJoinSession::__anon742b3a262102::__anon742b3a262202()
```

Лямбда AST · строки 796–796

```
796 Захват лямбды — [this, CreateArgs = MoveTemp(CreateArgs)]
796 Возвращает SyncClient->GetConcertClient()->CreateSession(ServerAdminEndpointId, CreateArgs)
```

<a id="sym-137221"></a>

## FDisasterRecoverySessionManager::CreateAndJoinSession::__anon742b3a262302

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 805 · function

```
FDisasterRecoverySessionManager::CreateAndJoinSession::__anon742b3a262302()
```

Лямбда AST · строки 805–805

```
805 Захват лямбды — [this]
805 Возвращает SyncClient->GetConcertClient()->MountSessionRepository(ServerAdminEndpointId, GetSessionRepositoryRootDir(), CurrentSessionRepositoryId, /*bCreateIfNotExist*/true, /*bAsDefault*/true)
```

<a id="sym-137222"></a>

## FDisasterRecoverySessionManager::RestoreAndJoinSession

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 812 · function

```
TFuture<TPair<bool,FText>> FDisasterRecoverySessionManager::RestoreAndJoinSession(TSharedPtr<FDisasterRecoverySession> Session,TSharedPtr<FConcertSessionActivity> ThroughActivity)
```

AST · строки 812–937

```
815 Если (HasInProgressSession())
817   Возвращает MakeFulfilledPromise<TPair<bool, FText>>(MakeTuple(false, LOCTEXT("FailedToRestoreAndJoin", "Failed to restore the session. Another session is already active."))).GetFuture()
820 Объявляет — TSharedPtr<TPromise<TPair<bool, FText>>> Promise = MakeShared<TPromise<TPair<bool, FText>>>();
821 Объявляет — FString SessionName = RecoveryService::MakeSessionName();
822 Объявляет — FGuid RepositoryId = FGuid::NewGuid();
823 Объявляет — TSharedPtr<FGuid> SrcSessionId = MakeShared<FGuid>();
826 Записывает в CurrentSessionRepositoryId значение RepositoryId
827 Записывает в CurrentSessionName значение SessionName
829 Объявляет — auto OnErrorFn = [this, Promise, RepositoryId](const FText& ErrorMsg) { if (RepositoryId == CurrentSessionRepositoryId) // Wasn't aborted. { CurrentSessionRepositoryId.Invalidate(); CurrentSessionName.Reset(); Promise->SetValue(MakeTuple(false, ErrorMsg)); } else // Failed, but was aborted first. { Promise->SetValue(MakeTuple(false, DisasterRecoveryUtil::GetOperationAbortedMessage())); } };
843 Объявляет — auto OnSessionRestoredFn = [this, Promise, RepositoryId]() { if (RepositoryId == CurrentSessionRepositoryId) // Wasn't aborted. { // 5 - Persist the local changes and signal completion to the client. UE_LOGF(LogDisasterRecovery, Verbose, "Persisting recovered changes..."); SyncClient->PersistAllSessionChanges(); UE_LOGF(LogDisasterRecovery, Verbose, "...Persisting recovered changes -> Done"); Promise->SetValue(MakeTuple(true, FText())); // Note: The restored session is added and notified in OnRecoverySessionStartup(). } else { Promise->SetValue(MakeTuple(false, DisasterRecoveryUtil::GetOperationAbortedMessage())); } };
860 Объявляет — auto OnNewSessionRepositoryMountedFn = [this, Promise, RepositoryId, ThroughActivity, SessionName, SrcSessionId, OnSessionRestoredFn, OnErrorFn]() { OnSessionRepositoryMountedInternal(RepositoryId); // Update internal state. if (RepositoryId != CurrentSessionRepositoryId) // Was aborted? { Promise->SetValue(MakeTuple(false, DisasterRecoveryUtil::GetOperationAbortedMessage())); return; } FConcertCopySessionArgs CopyArgs; CopyArgs.ArchiveNameOverride = SessionName; CopyArgs.bAutoConnect = true; // Join the session once copied. CopyArgs.SessionId = *SrcSessionId; // The session to copy. CopyArgs.SessionFilter.ActivityIdUpperBound = ThroughActivity->Activity.ActivityId; CopyArgs.SessionFilter.bOnlyLiveData = false; // Reapply all activities. CopyArgs.SessionFilter.bIncludeIgnoredActivities = false; // Don't restore ignored activities. (Like MultiUser activities recorded in a DisasterRecovery session) CopyArgs.SessionName = SessionName; // 4 - Create a new session from the source one and join it. TaskExecutor.Enqueue(MakeShared<FCreateAndJoinDisasterRecoverySessionTask>( [this, CopyArgs = MoveTemp(CopyArgs)](){ return SyncClient->GetConcertClient()->CopySession(ServerAdminEndpointId, CopyArgs); }, SyncClient, SessionName, OnSessionRestoredFn, OnErrorFn)); };
888 Объявляет — auto OnSessionIdLookupResultFn = [this, Promise, RepositoryId, SrcSessionId, Session, OnNewSessionRepositoryMountedFn, OnErrorFn](const FGuid& InSrcSessionId) { if (RepositoryId != CurrentSessionRepositoryId) // Was aborted? { Promise->SetValue(MakeTuple(false, DisasterRecoveryUtil::GetOperationAbortedMessage())); return; } if (!InSrcSessionId.IsValid()) // Not found? { OnSessionNotFoundInternal(Session->RepositoryId); // The session was likely deleted. Mark its repository to be discarded at the next start up. OnErrorFn(LOCTEXT("SessionNotFound", "Session not found.")); return; } *SrcSessionId = InSrcSessionId; // Store the session ID for the next task above. // 3- Mount a new repository to contain the new session (a new session is created from the one to restore). TaskExecutor.Enqueue(MakeShared<FMountDisasterRecoverySessionRepositoryTask>( [this, RepositoryId]() { return SyncClient->GetConcertClient()->MountSessionRepository(ServerAdminEndpointId, GetSessionRepositoryRootDir(), RepositoryId, /*bCreateIfNotExist*/true, /*bAsDefault*/true); }, OnNewSessionRepositoryMountedFn, OnErrorFn)); };
912 Объявляет — auto OnSrcRepositoryMountedFn = [this, Promise, RepositoryId, Session, OnErrorFn, OnSessionIdLookupResultFn]() { OnSessionRepositoryMountedInternal(Session->RepositoryId); // The session repository was mounted. Update internal state. if (RepositoryId != CurrentSessionRepositoryId) // Was aborted? { Promise->SetValue(MakeTuple(false, DisasterRecoveryUtil::GetOperationAbortedMessage())); return; } // 2- Search the session by name and retreive its ID. TaskExecutor.Enqueue(MakeShared<FLookupDisasterRecoverySessionIdTask>( [this](){ return SyncClient->GetConcertClient()->GetServerSessions(ServerAdminEndpointId); }, Session->SessionName, OnSessionIdLookupResultFn, OnErrorFn)); };
931 Вызывает TaskExecutor.Enqueue(MakeShared<FMountDisasterRecoverySessionRepositoryTask>( [this, Session]() { return SyncClient->GetConcertClient()->MountSessionRepository(ServerAdminEndpointId, Session->RepositoryRootDir, Session->RepositoryId, /*bCreateIfNotExist*/false, /*bAsDefault*/false); }, OnSrcRepositoryMountedFn, OnErrorFn))
936 Возвращает Promise->GetFuture()
```

<a id="sym-137223"></a>

## FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262402

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 830 · function

```
FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262402(const FText& ErrorMsg)
```

Лямбда AST · строки 830–841

```
829 Захват лямбды — [this, Promise, RepositoryId]
831 Если (RepositoryId == CurrentSessionRepositoryId)
833   Вызывает CurrentSessionRepositoryId.Invalidate()
834   Вызывает CurrentSessionName.Reset()
835   Вызывает Promise->SetValue(MakeTuple(false, ErrorMsg))
837 Иначе
839   Вызывает Promise->SetValue(MakeTuple(false, DisasterRecoveryUtil::GetOperationAbortedMessage()))
```

<a id="sym-137224"></a>

## FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262502

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 844 · function

```
FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262502()
```

Лямбда AST · строки 844–858

```
843 Захват лямбды — [this, Promise, RepositoryId]
845 Если (RepositoryId == CurrentSessionRepositoryId)
848   Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "Persisting recovered changes...")
849   Вызывает SyncClient->PersistAllSessionChanges()
850   Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "...Persisting recovered changes -> Done")
851   Вызывает Promise->SetValue(MakeTuple(true, FText()))
854 Иначе
856   Вызывает Promise->SetValue(MakeTuple(false, DisasterRecoveryUtil::GetOperationAbortedMessage()))
```

<a id="sym-137225"></a>

## FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262602

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 861 · function

```
FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262602()
```

Лямбда AST · строки 861–886

```
860 Захват лямбды — [this, Promise, RepositoryId, ThroughActivity, SessionName, SrcSessionId, OnSessionRestoredFn, OnErrorFn]
862 Вызывает OnSessionRepositoryMountedInternal(RepositoryId)
864 Если (RepositoryId != CurrentSessionRepositoryId)
866   Вызывает Promise->SetValue(MakeTuple(false, DisasterRecoveryUtil::GetOperationAbortedMessage()))
867   Завершает вызов без значения
870 Объявляет — FConcertCopySessionArgs CopyArgs;
871 Записывает в CopyArgs.ArchiveNameOverride значение SessionName
872 Записывает в CopyArgs.bAutoConnect значение true
873 Записывает в CopyArgs.SessionId значение *SrcSessionId
874 Записывает в CopyArgs.SessionFilter.ActivityIdUpperBound значение ThroughActivity->Activity.ActivityId
875 Записывает в CopyArgs.SessionFilter.bOnlyLiveData значение false
876 Записывает в CopyArgs.SessionFilter.bIncludeIgnoredActivities значение false
877 Записывает в CopyArgs.SessionName значение SessionName
880 Вызывает TaskExecutor.Enqueue(MakeShared<FCreateAndJoinDisasterRecoverySessionTask>( [this, CopyArgs = MoveTemp(CopyArgs)](){ return SyncClient->GetConcertClient()->CopySession(ServerAdminEndpointId, CopyArgs); }, SyncClient, SessionName, OnSessionRestoredFn, OnErrorFn))
```

<a id="sym-137226"></a>

## FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262602::__anon742b3a262702

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 881 · function

```
FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262602::__anon742b3a262702()
```

Лямбда AST · строки 881–881

```
881 Захват лямбды — [this, CopyArgs = MoveTemp(CopyArgs)]
881 Возвращает SyncClient->GetConcertClient()->CopySession(ServerAdminEndpointId, CopyArgs)
```

<a id="sym-137227"></a>

## FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262802

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 889 · function

```
FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262802(const FGuid& InSrcSessionId)
```

Лямбда AST · строки 889–910

```
888 Захват лямбды — [this, Promise, RepositoryId, SrcSessionId, Session, OnNewSessionRepositoryMountedFn, OnErrorFn]
890 Если (RepositoryId != CurrentSessionRepositoryId)
892   Вызывает Promise->SetValue(MakeTuple(false, DisasterRecoveryUtil::GetOperationAbortedMessage()))
893   Завершает вызов без значения
896 Если (!InSrcSessionId.IsValid())
898   Вызывает OnSessionNotFoundInternal(Session->RepositoryId)
899   Вызывает OnErrorFn(LOCTEXT("SessionNotFound", "Session not found."))
900   Завершает вызов без значения
903 Записывает в *SrcSessionId значение InSrcSessionId
906 Вызывает TaskExecutor.Enqueue(MakeShared<FMountDisasterRecoverySessionRepositoryTask>( [this, RepositoryId]() { return SyncClient->GetConcertClient()->MountSessionRepository(ServerAdminEndpointId, GetSessionRepositoryRootDir(), RepositoryId, /*bCreateIfNotExist*/true, /*bAsDefault*/true); }, OnNewSessionRepositoryMountedFn, OnErrorFn))
```

<a id="sym-137228"></a>

## FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262802::__anon742b3a262902

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 907 · function

```
FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262802::__anon742b3a262902()
```

Лямбда AST · строки 907–907

```
907 Захват лямбды — [this, RepositoryId]
907 Возвращает SyncClient->GetConcertClient()->MountSessionRepository(ServerAdminEndpointId, GetSessionRepositoryRootDir(), RepositoryId, /*bCreateIfNotExist*/true, /*bAsDefault*/true)
```

<a id="sym-137229"></a>

## FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262a02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 913 · function

```
FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262a02()
```

Лямбда AST · строки 913–928

```
912 Захват лямбды — [this, Promise, RepositoryId, Session, OnErrorFn, OnSessionIdLookupResultFn]
914 Вызывает OnSessionRepositoryMountedInternal(Session->RepositoryId)
916 Если (RepositoryId != CurrentSessionRepositoryId)
918   Вызывает Promise->SetValue(MakeTuple(false, DisasterRecoveryUtil::GetOperationAbortedMessage()))
919   Завершает вызов без значения
923 Вызывает TaskExecutor.Enqueue(MakeShared<FLookupDisasterRecoverySessionIdTask>( [this](){ return SyncClient->GetConcertClient()->GetServerSessions(ServerAdminEndpointId); }, Session->SessionName, OnSessionIdLookupResultFn, OnErrorFn))
```

<a id="sym-137230"></a>

## FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262a02::__anon742b3a262b02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 924 · function

```
FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262a02::__anon742b3a262b02()
```

Лямбда AST · строки 924–924

```
924 Захват лямбды — [this]
924 Возвращает SyncClient->GetConcertClient()->GetServerSessions(ServerAdminEndpointId)
```

<a id="sym-137231"></a>

## FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262c02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 932 · function

```
FDisasterRecoverySessionManager::RestoreAndJoinSession::__anon742b3a262c02()
```

Лямбда AST · строки 932–932

```
932 Захват лямбды — [this, Session]
932 Возвращает SyncClient->GetConcertClient()->MountSessionRepository(ServerAdminEndpointId, Session->RepositoryRootDir, Session->RepositoryId, /*bCreateIfNotExist*/false, /*bAsDefault*/false)
```

<a id="sym-137232"></a>

## FDisasterRecoverySessionManager::LeaveSession

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 939 · function

```
void FDisasterRecoverySessionManager::LeaveSession()
```

AST · строки 939–953

```
942 Если (HasInProgressSession())
944   Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "Leaving session '%ls'. RepositoryID: %ls)", *CurrentSessionName, *CurrentSessionRepositoryId.ToString())
947   Вызывает SyncClient->GetConcertClient()->DisconnectSession()
950   Вызывает CurrentSessionRepositoryId.Invalidate()
951   Вызывает CurrentSessionName.Reset()
```

<a id="sym-137233"></a>

## FDisasterRecoverySessionManager::HasInProgressSession

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 955 · function

```
bool FDisasterRecoverySessionManager::HasInProgressSession() const
```

Возвращает результат CurrentSessionRepositoryId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 955–958

```
957 Возвращает CurrentSessionRepositoryId.IsValid()
```

<a id="sym-137234"></a>

## FDisasterRecoverySessionManager::OnRecoverySessionStartup

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 960 · function

```
void FDisasterRecoverySessionManager::OnRecoverySessionStartup(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 960–1001

```
963 Объявляет — DisasterRecoveryUtil::ScopedRecoveryInfoExclusiveUpdater ScopedRecoveryUpdater(RecoveryInfoPathname, SessionsCacheRevision);
964 Объявляет — FDisasterRecoveryInfo& RecoveryInfo = ScopedRecoveryUpdater.Info();
967 Вызывает RecoveryInfo.ActiveSessions.RemoveAll([&RecoveryInfo](const FDisasterRecoverySession& Candidate) { if (Candidate.ClientProcessId == 0 && (Candidate.MountedByProcessId == 0 || Candidate.MountedByProcessId == FPlatformProcess::GetCurrentProcessId())) // Not used by another instance. { // Insert the session to the recent list. (Newest are at the front) RecoveryInfo.RecentSessions.Insert(Candidate, 0); RecoveryInfo.RecentSessions[0].Flags |= static_cast<uint8>(EDisasterRecoverySessionFlags::Recent); return true; // Yes, remove it from the list of active session. } return false; // Keep it active, this session is locked by another instance. })
981 Если (CurrentSessionName == InSession->GetSessionInfo().SessionName)
983   Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "Recovery session '%ls' started. RepositoryID: %ls)", *CurrentSessionName, *CurrentSessionRepositoryId.ToString())
986   Объявляет — FDisasterRecoverySession& RecoverySession = RecoveryInfo.ActiveSessions.AddDefaulted_GetRef();
987   Записывает в RecoverySession.RepositoryRootDir значение GetSessionRepositoryRootDir()
988   Записывает в RecoverySession.SessionName значение InSession->GetSessionInfo().SessionName
989   Записывает в RecoverySession.MountedByProcessId значение FPlatformProcess::GetCurrentProcessId()
990   Записывает в RecoverySession.ClientProcessId значение FPlatformProcess::GetCurrentProcessId()
991   Записывает в RecoverySession.RepositoryId значение CurrentSessionRepositoryId
992   Записывает в RecoverySession.Flags значение FPlatformMisc::IsDebuggerPresent() ? static_cast<uint8>(EDisasterRecoverySessionFlags::DebuggerAttached) : static_cast<uint8>(EDisasterRecoverySessionFlags::None)
995   Вызывает RecoveryInfo.PendingSessions.RemoveAll([this](const FDisasterRecoverySession& RemoveCandidate) { return RemoveCandidate.RepositoryId == CurrentSessionRepositoryId; })
1000 Вызывает UpdateSessionsCache()
```

<a id="sym-137235"></a>

## FDisasterRecoverySessionManager::OnRecoverySessionStartup::__anon742b3a262d02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 968 · function

```
FDisasterRecoverySessionManager::OnRecoverySessionStartup::__anon742b3a262d02(const FDisasterRecoverySession& Candidate)
```

Лямбда AST · строки 968–978

```
967 Захват лямбды — [&RecoveryInfo]
969 Если (Candidate.ClientProcessId == 0 && (Candidate.MountedByProcessId == 0 || Candidate.MountedByProcessId == FPlatformProcess::GetCurrentProcessId()))
972   Вызывает RecoveryInfo.RecentSessions.Insert(Candidate, 0)
973   Обновляет RecoveryInfo.RecentSessions[0].Flags операцией |= с static_cast<uint8>(EDisasterRecoverySessionFlags::Recent)
974   Возвращает true
977 Возвращает false
```

<a id="sym-137236"></a>

## FDisasterRecoverySessionManager::OnRecoverySessionStartup::__anon742b3a262e02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 995 · function

```
FDisasterRecoverySessionManager::OnRecoverySessionStartup::__anon742b3a262e02(const FDisasterRecoverySession& RemoveCandidate)
```

Лямбда AST · строки 995–995

```
995 Захват лямбды — [this]
995 Возвращает RemoveCandidate.RepositoryId == CurrentSessionRepositoryId
```

<a id="sym-137237"></a>

## FDisasterRecoverySessionManager::OnRecoverySessionShutdown

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1003 · function

```
void FDisasterRecoverySessionManager::OnRecoverySessionShutdown(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 1003–1037

```
1006 Объявляет — DisasterRecoveryUtil::ScopedRecoveryInfoExclusiveUpdater ScopedRecoveryUpdater(RecoveryInfoPathname, SessionsCacheRevision);
1007 Объявляет — FDisasterRecoveryInfo& RecoveryInfo = ScopedRecoveryUpdater.Info();
1010 Объявляет — int32 ThisProcessId = FPlatformProcess::GetCurrentProcessId();
1011 Вызывает RecoveryInfo.ActiveSessions.RemoveAll([this, ThisProcessId, &RecoveryInfo, &ScopedRecoveryUpdater, &InSession](const FDisasterRecoverySession& Session) { if (Session.ClientProcessId == ThisProcessId) { if (Session.RepositoryId == CurrentSessionRepositoryId) // Is this the async callback for the current session? { CurrentSessionRepositoryId.Invalidate(); CurrentSessionName.Reset(); } // Add the most recent session at the front of the recent list. RecoveryInfo.RecentSessions.Insert(Session, 0); RecoveryInfo.RecentSessions[0].ClientProcessId = 0; RecoveryInfo.RecentSessions[0].Flags = static_cast<uint8>(EDisasterRecoverySessionFlags::Recent); if (EnumHasAnyFlags(static_cast<EDisasterRecoverySessionFlags>(Session.Flags), EDisasterRecoverySessionFlags::DebuggerAttached)) { RecoveryInfo.RecentSessions[0].Flags |= static_cast<uint8>(EDisasterRecoverySessionFlags::DebuggerAttached); } UE_LOGF(LogDisasterRecovery, Verbose, "Recovery session '%ls' was shutdown normally", *InSession->GetSessionInfo().SessionName); return true; // Remove from the active list. } return false; // Keep it in the active list. })
1036 Вызывает UpdateSessionsCache()
```

<a id="sym-137238"></a>

## FDisasterRecoverySessionManager::OnRecoverySessionShutdown::__anon742b3a262f02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1012 · function

```
FDisasterRecoverySessionManager::OnRecoverySessionShutdown::__anon742b3a262f02(const FDisasterRecoverySession& Session)
```

Лямбда AST · строки 1012–1033

```
1011 Захват лямбды — [this, ThisProcessId, &RecoveryInfo, &ScopedRecoveryUpdater, &InSession]
1013 Если (Session.ClientProcessId == ThisProcessId)
1015   Если (Session.RepositoryId == CurrentSessionRepositoryId)
1017     Вызывает CurrentSessionRepositoryId.Invalidate()
1018     Вызывает CurrentSessionName.Reset()
1022   Вызывает RecoveryInfo.RecentSessions.Insert(Session, 0)
1023   Записывает в RecoveryInfo.RecentSessions[0].ClientProcessId значение 0
1024   Записывает в RecoveryInfo.RecentSessions[0].Flags значение static_cast<uint8>(EDisasterRecoverySessionFlags::Recent)
1025   Если (EnumHasAnyFlags(static_cast<EDisasterRecoverySessionFlags>(Session.Flags), EDisasterRecoverySessionFlags::DebuggerAttached))
1027     Обновляет RecoveryInfo.RecentSessions[0].Flags операцией |= с static_cast<uint8>(EDisasterRecoverySessionFlags::DebuggerAttached)
1029   Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "Recovery session '%ls' was shutdown normally", *InSession->GetSessionInfo().SessionName)
1030   Возвращает true
1032 Возвращает false
```

<a id="sym-137239"></a>

## FDisasterRecoverySessionManager::OnSessionNotFoundInternal

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1039 · function

```
void FDisasterRecoverySessionManager::OnSessionNotFoundInternal(const FGuid & RepositoryId)
```

AST · строки 1039–1057

```
1042 Объявляет — DisasterRecoveryUtil::ScopedRecoveryInfoExclusiveUpdater ScopedRecoveryUpdater(RecoveryInfoPathname, SessionsCacheRevision);
1043 Объявляет — FDisasterRecoveryInfo& RecoveryInfo = ScopedRecoveryUpdater.Info();
1046 Вызывает RecoveryInfo.ActiveSessions.RemoveAll([RepositoryId](const FDisasterRecoverySession& Candidate) { return RepositoryId == Candidate.RepositoryId; })
1047 Вызывает RecoveryInfo.RecentSessions.RemoveAll([RepositoryId](const FDisasterRecoverySession& Candidate) { return RepositoryId == Candidate.RepositoryId; })
1048 Вызывает RecoveryInfo.ImportedSessions.RemoveAll([RepositoryId](const FDisasterRecoverySession& Candidate) { return RepositoryId == Candidate.RepositoryId; })
1049 Вызывает RecoveryInfo.DiscardedRepositoryIds.Add(RepositoryId)
1053 Если (SessionsCache.RemoveAll([RepositoryId](const TSharedRef<FDisasterRecoverySession>& Candidate) { return RepositoryId == Candidate->RepositoryId; }))
1055   Вызывает OnSessionRemoved().Broadcast(RepositoryId)
```

<a id="sym-137240"></a>

## FDisasterRecoverySessionManager::OnSessionNotFoundInternal::__anon742b3a263002

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1046 · function

```
FDisasterRecoverySessionManager::OnSessionNotFoundInternal::__anon742b3a263002(const FDisasterRecoverySession& Candidate)
```

Лямбда AST · строки 1046–1046

```
1046 Захват лямбды — [RepositoryId]
1046 Возвращает RepositoryId == Candidate.RepositoryId
```

<a id="sym-137241"></a>

## FDisasterRecoverySessionManager::OnSessionNotFoundInternal::__anon742b3a263102

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1047 · function

```
FDisasterRecoverySessionManager::OnSessionNotFoundInternal::__anon742b3a263102(const FDisasterRecoverySession& Candidate)
```

Лямбда AST · строки 1047–1047

```
1047 Захват лямбды — [RepositoryId]
1047 Возвращает RepositoryId == Candidate.RepositoryId
```

<a id="sym-137242"></a>

## FDisasterRecoverySessionManager::OnSessionNotFoundInternal::__anon742b3a263202

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1048 · function

```
FDisasterRecoverySessionManager::OnSessionNotFoundInternal::__anon742b3a263202(const FDisasterRecoverySession& Candidate)
```

Лямбда AST · строки 1048–1048

```
1048 Захват лямбды — [RepositoryId]
1048 Возвращает RepositoryId == Candidate.RepositoryId
```

<a id="sym-137243"></a>

## FDisasterRecoverySessionManager::OnSessionNotFoundInternal::__anon742b3a263302

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1053 · function

```
FDisasterRecoverySessionManager::OnSessionNotFoundInternal::__anon742b3a263302(const TSharedRef<FDisasterRecoverySession>& Candidate)
```

Лямбда AST · строки 1053–1053

```
1053 Захват лямбды — [RepositoryId]
1053 Возвращает RepositoryId == Candidate->RepositoryId
```

<a id="sym-137244"></a>

## FDisasterRecoverySessionManager::OnSessionRepositoriesDiscardedInternal

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1059 · function

```
void FDisasterRecoverySessionManager::OnSessionRepositoriesDiscardedInternal(const TArray<FGuid> & DiscardedRepositoryIds)
```

AST · строки 1059–1083

```
1062 Объявляет — DisasterRecoveryUtil::ScopedRecoveryInfoExclusiveUpdater ScopedRecoveryUpdater(RecoveryInfoPathname, SessionsCacheRevision);
1063 Объявляет — FDisasterRecoveryInfo& RecoveryInfo = ScopedRecoveryUpdater.Info();
1066 Перебор — for (const FGuid& RepositoryId : DiscardedRepositoryIds)
1068   Вызывает RecoveryInfo.ActiveSessions.RemoveAll([RepositoryId](const FDisasterRecoverySession& Candidate) { return RepositoryId == Candidate.RepositoryId; })
1069   Вызывает RecoveryInfo.RecentSessions.RemoveAll([RepositoryId](const FDisasterRecoverySession& Candidate) { return RepositoryId == Candidate.RepositoryId; })
1070   Вызывает RecoveryInfo.ImportedSessions.RemoveAll([RepositoryId](const FDisasterRecoverySession& Candidate) { return RepositoryId == Candidate.RepositoryId; })
1071   Вызывает RecoveryInfo.DiscardedRepositoryIds.RemoveAll([RepositoryId](const FGuid& Candidate) { return RepositoryId == Candidate; })
1076 Перебор — for (const FGuid& RepositoryId : DiscardedRepositoryIds)
1078   Если (SessionsCache.RemoveAll([RepositoryId](const TSharedRef<FDisasterRecoverySession>& Candidate) { return RepositoryId == Candidate->RepositoryId; }))
1080     Вызывает OnSessionRemoved().Broadcast(RepositoryId)
```

<a id="sym-137245"></a>

## FDisasterRecoverySessionManager::OnSessionRepositoriesDiscardedInternal::__anon742b3a263402

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1068 · function

```
FDisasterRecoverySessionManager::OnSessionRepositoriesDiscardedInternal::__anon742b3a263402(const FDisasterRecoverySession& Candidate)
```

Лямбда AST · строки 1068–1068

```
1068 Захват лямбды — [RepositoryId]
1068 Возвращает RepositoryId == Candidate.RepositoryId
```

<a id="sym-137246"></a>

## FDisasterRecoverySessionManager::OnSessionRepositoriesDiscardedInternal::__anon742b3a263502

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1069 · function

```
FDisasterRecoverySessionManager::OnSessionRepositoriesDiscardedInternal::__anon742b3a263502(const FDisasterRecoverySession& Candidate)
```

Лямбда AST · строки 1069–1069

```
1069 Захват лямбды — [RepositoryId]
1069 Возвращает RepositoryId == Candidate.RepositoryId
```

<a id="sym-137247"></a>

## FDisasterRecoverySessionManager::OnSessionRepositoriesDiscardedInternal::__anon742b3a263602

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1070 · function

```
FDisasterRecoverySessionManager::OnSessionRepositoriesDiscardedInternal::__anon742b3a263602(const FDisasterRecoverySession& Candidate)
```

Лямбда AST · строки 1070–1070

```
1070 Захват лямбды — [RepositoryId]
1070 Возвращает RepositoryId == Candidate.RepositoryId
```

<a id="sym-137248"></a>

## FDisasterRecoverySessionManager::OnSessionRepositoriesDiscardedInternal::__anon742b3a263702

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1071 · function

```
FDisasterRecoverySessionManager::OnSessionRepositoriesDiscardedInternal::__anon742b3a263702(const FGuid& Candidate)
```

Лямбда AST · строки 1071–1071

```
1071 Захват лямбды — [RepositoryId]
1071 Возвращает RepositoryId == Candidate
```

<a id="sym-137249"></a>

## FDisasterRecoverySessionManager::OnSessionRepositoriesDiscardedInternal::__anon742b3a263802

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1078 · function

```
FDisasterRecoverySessionManager::OnSessionRepositoriesDiscardedInternal::__anon742b3a263802(const TSharedRef<FDisasterRecoverySession>& Candidate)
```

Лямбда AST · строки 1078–1078

```
1078 Захват лямбды — [RepositoryId]
1078 Возвращает RepositoryId == Candidate->RepositoryId
```

<a id="sym-137250"></a>

## FDisasterRecoverySessionManager::OnSessionRepositoryMountedInternal

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1085 · function

```
void FDisasterRecoverySessionManager::OnSessionRepositoryMountedInternal(const FGuid & RepositoryId)
```

AST · строки 1085–1123

```
1087 Объявляет — int32 ThisProcessId = FPlatformProcess::GetCurrentProcessId();
1090 Объявляет — DisasterRecoveryUtil::ScopedRecoveryInfoExclusiveUpdater ScopedRecoveryUpdater(RecoveryInfoPathname, SessionsCacheRevision);
1091 Объявляет — FDisasterRecoveryInfo& RecoveryInfo = ScopedRecoveryUpdater.Info();
1093 Если (FDisasterRecoverySession* Active = RecoveryInfo.ActiveSessions.FindByPredicate([&RepositoryId](const FDisasterRecoverySession& Candidate) { return Candidate.RepositoryId == RepositoryId; }))
1095   Записывает в Active->MountedByProcessId значение ThisProcessId
1097 Иначе
1097   Если (FDisasterRecoverySession* Recent = RecoveryInfo.RecentSessions.FindByPredicate([&RepositoryId](const FDisasterRecoverySession& Candidate) { return Candidate.RepositoryId == RepositoryId; }))
1099     Записывает в Recent->MountedByProcessId значение ThisProcessId
1101   Иначе
1101     Если (FDisasterRecoverySession* Imported = RecoveryInfo.ImportedSessions.FindByPredicate([&RepositoryId](const FDisasterRecoverySession& Candidate) { return Candidate.RepositoryId == RepositoryId; }))
1103       Записывает в Imported->MountedByProcessId значение ThisProcessId
1105     Иначе
1107       Объявляет — FDisasterRecoverySession PendingSession;
1108       Записывает в PendingSession.RepositoryId значение RepositoryId
1109       Записывает в PendingSession.MountedByProcessId значение ThisProcessId
1110       Вызывает RecoveryInfo.PendingSessions.Add(MoveTemp(PendingSession))
1115 Если (TSharedRef<FDisasterRecoverySession>* UpdatedSession = SessionsCache.FindByPredicate([RepositoryId](const TSharedRef<FDisasterRecoverySession>& Candidate) { return Candidate->RepositoryId == RepositoryId; }))
1117   Если ((*UpdatedSession)->MountedByProcessId != ThisProcessId)
1119     Записывает в (*UpdatedSession)->MountedByProcessId значение ThisProcessId
1120     Вызывает OnSessionUpdated().Broadcast((*UpdatedSession))
```

<a id="sym-137251"></a>

## FDisasterRecoverySessionManager::OnSessionRepositoryMountedInternal::__anon742b3a263902

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1093 · function

```
FDisasterRecoverySessionManager::OnSessionRepositoryMountedInternal::__anon742b3a263902(const FDisasterRecoverySession& Candidate)
```

Лямбда AST · строки 1093–1093

```
1093 Захват лямбды — [&RepositoryId]
1093 Возвращает Candidate.RepositoryId == RepositoryId
```

<a id="sym-137252"></a>

## FDisasterRecoverySessionManager::OnSessionRepositoryMountedInternal::__anon742b3a263a02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1097 · function

```
FDisasterRecoverySessionManager::OnSessionRepositoryMountedInternal::__anon742b3a263a02(const FDisasterRecoverySession& Candidate)
```

Лямбда AST · строки 1097–1097

```
1097 Захват лямбды — [&RepositoryId]
1097 Возвращает Candidate.RepositoryId == RepositoryId
```

<a id="sym-137253"></a>

## FDisasterRecoverySessionManager::OnSessionRepositoryMountedInternal::__anon742b3a263b02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1101 · function

```
FDisasterRecoverySessionManager::OnSessionRepositoryMountedInternal::__anon742b3a263b02(const FDisasterRecoverySession& Candidate)
```

Лямбда AST · строки 1101–1101

```
1101 Захват лямбды — [&RepositoryId]
1101 Возвращает Candidate.RepositoryId == RepositoryId
```

<a id="sym-137254"></a>

## FDisasterRecoverySessionManager::OnSessionRepositoryMountedInternal::__anon742b3a263c02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1115 · function

```
FDisasterRecoverySessionManager::OnSessionRepositoryMountedInternal::__anon742b3a263c02(const TSharedRef<FDisasterRecoverySession>& Candidate)
```

Лямбда AST · строки 1115–1115

```
1115 Захват лямбды — [RepositoryId]
1115 Возвращает Candidate->RepositoryId == RepositoryId
```

<a id="sym-137255"></a>

## FDisasterRecoverySessionManager::OnSessionImportedInternal

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1125 · function

```
void FDisasterRecoverySessionManager::OnSessionImportedInternal(const TSharedRef<FDisasterRecoverySession> & ImportedSession)
```

AST · строки 1125–1135

```
1128 Объявляет — DisasterRecoveryUtil::ScopedRecoveryInfoExclusiveUpdater ScopedRecoveryUpdater(RecoveryInfoPathname, SessionsCacheRevision);
1129 Вызывает ScopedRecoveryUpdater.Info().ImportedSessions.Insert(*ImportedSession, 0)
1133 Вызывает SessionsCache.Add(ImportedSession)
1134 Вызывает OnSessionAdded().Broadcast(ImportedSession)
```

<a id="sym-137256"></a>

## FDisasterRecoverySessionManager::GetSessionRepositoryRootDir

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1137 · function

```
FString FDisasterRecoverySessionManager::GetSessionRepositoryRootDir() const
```

AST · строки 1137–1146

```
1139 Объявляет — const FString& RootDir = GetDefault<UDisasterRecoverClientConfig>()->RecoverySessionDir.Path;
1140 Если (!RootDir.IsEmpty() && (IFileManager::Get().DirectoryExists(*RootDir) || IFileManager::Get().MakeDirectory(*RootDir, /*Tree*/true)))
1142   Возвращает RootDir
1145 Возвращает FPaths::ProjectSavedDir() / Role / TEXT("Sessions")
```

<a id="sym-137257"></a>

## FDisasterRecoverySessionManager::OnSessionRepositoryFilesModified

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1148 · function

```
void FDisasterRecoverySessionManager::OnSessionRepositoryFilesModified(const TArray<FFileChangeData> & InFileChanges)
```

AST · строки 1148–1161

```
1150 Перебор — for (const FFileChangeData& FileChangeData : InFileChanges)
1152   Если (FileChangeData.Action == FFileChangeData::EFileChangeAction::FCA_Modified && FileChangeData.Filename.EndsWith(GetDisasterRecoveryInfoFilename()))
1154     Если (DisasterRecoveryUtil::GetDisasterRecoveryInfoVersion(RecoveryInfoPathname) != SessionsCacheRevision)
1156       Вызывает Refresh()
1158     Завершает вызов без значения
```

<a id="sym-137258"></a>

## FDisasterRecoverySessionManager::GetDisasterRecoveryInfoPath

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1163 · function

```
FString FDisasterRecoverySessionManager::GetDisasterRecoveryInfoPath() const
```

AST · строки 1163–1166

```
1165 Возвращает FPaths::ProjectSavedDir() / Role
```

<a id="sym-137259"></a>

## FDisasterRecoverySessionManager::GetDisasterRecoveryInfoFilename

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1168 · function

```
const TCHAR * FDisasterRecoverySessionManager::GetDisasterRecoveryInfoFilename() const
```

Возвращает результат TEXT с аргументами "RecoveryInfo.json". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1168–1171

```
1170 Возвращает TEXT("RecoveryInfo.json")
```

<a id="sym-137260"></a>

## FDisasterRecoverySessionManager::GetDisasterRecoveryInfoPathname

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1173 · function

```
FString FDisasterRecoverySessionManager::GetDisasterRecoveryInfoPathname() const
```

AST · строки 1173–1176

```
1175 Возвращает GetDisasterRecoveryInfoPath() / GetDisasterRecoveryInfoFilename()
```

<a id="sym-137261"></a>

## FDisasterRecoverySessionManager::GetRecentSessionMaxCount

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1178 · function

```
int32 FDisasterRecoverySessionManager::GetRecentSessionMaxCount() const
```

AST · строки 1178–1181

```
1180 Возвращает FMath::Max(0, GetDefault<UDisasterRecoverClientConfig>()->RecentSessionMaxCount)
```

<a id="sym-137262"></a>

## FDisasterRecoverySessionManager::GetImportedSessionMaxCount

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.cpp, строка 1183 · function

```
int32 FDisasterRecoverySessionManager::GetImportedSessionMaxCount() const
```

AST · строки 1183–1186

```
1185 Возвращает FMath::Max(0, GetDefault<UDisasterRecoverClientConfig>()->ImportedSessionMaxCount)
```

<a id="sym-137263"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 11 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnDisasterRecoverySessionAdded,TSharedRef<FDisasterRecoverySession>)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDisasterRecoverySessionAdded,TSharedRef<FDisasterRecoverySession>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-137264"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 14 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnDisasterRecoverySessionRemoved,const FGuid &)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDisasterRecoverySessionRemoved,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-137265"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 17 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnDisasterRecoverySessionUpdated,TSharedRef<FDisasterRecoverySession>)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDisasterRecoverySessionUpdated,TSharedRef<FDisasterRecoverySession>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-137266"></a>

## FDisasterRecoverySessionManager::FDisasterRecoverySessionManager

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 35 · prototype

```
FDisasterRecoverySessionManager::FDisasterRecoverySessionManager(const FString & InRole,TSharedPtr<IConcertSyncClient> InSyncClient)
```

[Разбор связанной реализации](symbols-0138.md#sym-137177)

Комментарий исходника

```
Construct the disaster recovery session manager.
@param InRole The role as passed to Concert to identify the context in used.
@param InSyncClient The disaster recovery sync client that will be used to connect to the server (Expected to be configured and started up)
@note The manager resolves the Concert server corresponding the configured property UConcertClientConfig::DefaultServerURL.
```

<a id="sym-137267"></a>

## FDisasterRecoverySessionManager::~FDisasterRecoverySessionManager

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 38 · prototype

```
FDisasterRecoverySessionManager::~FDisasterRecoverySessionManager()
```

[Разбор связанной реализации](symbols-0138.md#sym-137183)

Комментарий исходника

```
Destruct the disaster recovery session manager.
```

<a id="sym-137268"></a>

## FDisasterRecoverySessionManager::HasRecoverableCandidates

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 46 · prototype

```
TFuture<bool> FDisasterRecoverySessionManager::HasRecoverableCandidates()
```

[Разбор связанной реализации](symbols-0138.md#sym-137200)

Комментарий исходника

```
Evaluates if at least one session is candidate to be recovered at boot time, so that the Recovery UI can be shown to the user. To be candidate, a
session must not be mounted by another instance and must have at least one recoverable transactions.
@return A future containing the result of the evaluation, true if a candidate exist, false otherwise.
@note All evaluated candidates are locked by the process, preventing concurrent instances from loading/deleting the session.
```

<a id="sym-137269"></a>

## FDisasterRecoverySessionManager::GetSessions

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 53 · function

```
const TArray<TSharedRef<FDisasterRecoverySession>> & FDisasterRecoverySessionManager::GetSessions() const
```

Границы Ctags · строки 53–53

```
53 Возвращает SessionsCache
```

<a id="sym-137270"></a>

## FDisasterRecoverySessionManager::OnSessionAdded

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 56 · function

```
FOnDisasterRecoverySessionAdded & FDisasterRecoverySessionManager::OnSessionAdded()
```

Границы Ctags · строки 56–56

```
56 Возвращает OnDisasterRecoverySessionAddedDelegate
```

<a id="sym-137271"></a>

## FDisasterRecoverySessionManager::OnSessionRemoved

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 59 · function

```
FOnDisasterRecoverySessionRemoved & FDisasterRecoverySessionManager::OnSessionRemoved()
```

Границы Ctags · строки 59–59

```
59 Возвращает OnDisasterRecoverySessionRemovedDelegate
```

<a id="sym-137272"></a>

## FDisasterRecoverySessionManager::OnSessionUpdated

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 62 · function

```
FOnDisasterRecoverySessionUpdated & FDisasterRecoverySessionManager::OnSessionUpdated()
```

Границы Ctags · строки 62–62

```
62 Возвращает OnDisasterRecoverySessionUpdatedDelegate
```

<a id="sym-137273"></a>

## FDisasterRecoverySessionManager::LoadSession

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 69 · prototype

```
TFuture<TVariant<TSharedPtr<FConcertActivityStream>,FText>> FDisasterRecoverySessionManager::LoadSession(TSharedRef<FDisasterRecoverySession> Session)
```

[Разбор связанной реализации](symbols-0138.md#sym-137204)

Комментарий исходника

```
Load the specified session activities into an activity stream if the session repository is not already mounted by another process.
@param Session The session to load.
@return A future containing the activity stream if succeeded or an error message in case of failure.
```

<a id="sym-137274"></a>

## FDisasterRecoverySessionManager::ImportSession

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 78 · prototype

```
TVariant<TSharedPtr<FDisasterRecoverySession>,FText> FDisasterRecoverySessionManager::ImportSession(const FString & SessionInfoPathname)
```

[Разбор связанной реализации](symbols-0138.md#sym-137210)

Комментарий исходника

```
Import a session from a crash report for inspection. The function expects to find the 'SessionInfo.json' and 'Session.db' files and optionally the 'Transactions' and 'Packages' directory
in the same folder. The function will recreate a repository for the session and copy the files. The session activities is not loaded until the user call LoadSession().
@param SessionInfoPathname Path to the 'SessionInfo.json'
@return A pointer on the session if the session was imported or an error message in case of failure.
@note OnSessionAdded() is invoked on successful import.
```

<a id="sym-137275"></a>

## FDisasterRecoverySessionManager::DiscardSession

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 86 · prototype

```
TFuture<TPair<bool,FText>> FDisasterRecoverySessionManager::DiscardSession(const FDisasterRecoverySession & Session)
```

[Разбор связанной реализации](symbols-0138.md#sym-137211)

Комментарий исходника

```
Discard the specified session, deleting all its files. The session cannot be discarded if it repository is mounted by another process.
@param The session to discard.
@return True if the session was discarded, false and an error message if it failed.
@note OnSessionRemoved() is invoked if the session is discarded successfully.
```

<a id="sym-137276"></a>

## FDisasterRecoverySessionManager::CreateAndJoinSession

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 93 · prototype

```
TFuture<TPair<bool,FText>> FDisasterRecoverySessionManager::CreateAndJoinSession()
```

[Разбор связанной реализации](symbols-0138.md#sym-137216)

Комментарий исходника

```
Create a new session and join it.
@return True if the session is created and joined successfully, false and an error message if an error occurred.
@note OnSessionAdded() is invoked on successful creation.
```

<a id="sym-137277"></a>

## FDisasterRecoverySessionManager::RestoreAndJoinSession

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 102 · prototype

```
TFuture<TPair<bool,FText>> FDisasterRecoverySessionManager::RestoreAndJoinSession(TSharedPtr<FDisasterRecoverySession> ArchivedSession,TSharedPtr<FConcertSessionActivity> ThroughActivity)
```

[Разбор связанной реализации](symbols-0138.md#sym-137222)

Комментарий исходника

```
Create a new session from an archived session, up to a given point in time in that session.
@param ArchivedSession The archived session to restore.
@param ThroughActivity Restore the archived session activities up to this point in time (included).
@return True if the session was discarded, false and an error message if it failed.
@note OnSessionAdded() is invoked if the session is created and the original archived session remains unmodified.
```

<a id="sym-137278"></a>

## FDisasterRecoverySessionManager::LeaveSession

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 105 · prototype

```
void FDisasterRecoverySessionManager::LeaveSession()
```

[Разбор связанной реализации](symbols-0138.md#sym-137232)

Комментарий исходника

```
Leave the current live session, if any. If is safe to call the function even if the user doesn't have a live session in progress.
```

<a id="sym-137279"></a>

## FDisasterRecoverySessionManager::HasInProgressSession

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 108 · prototype

```
bool FDisasterRecoverySessionManager::HasInProgressSession() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137233)

Комментарий исходника

```
Check if the client has a live session in progress. This return true as soon as CreateAndJoinSession()/RestoreAndJoinSession() is called and returns false after LeaveSession() returns (or an error occurs provoking the user to not connect/disconnect).
```

<a id="sym-137280"></a>

## FDisasterRecoverySessionManager::Refresh

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 111 · prototype

```
void FDisasterRecoverySessionManager::Refresh()
```

[Разбор связанной реализации](symbols-0138.md#sym-137191)

Комментарий исходника

```
Reload the recovery info file, update the session cache and fire delegates accordingly. This detects if a concurrent instance crashed (without updating the itself) and update the state accordingly.
```

<a id="sym-137281"></a>

## FDisasterRecoverySessionManager::InitAndRotateSessions

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 115 · prototype

```
TArray<FGuid> FDisasterRecoverySessionManager::InitAndRotateSessions()
```

[Разбор связанной реализации](symbols-0138.md#sym-137184)

Комментарий исходника

```
Rotate and return the list of expired sessions.
```

<a id="sym-137282"></a>

## FDisasterRecoverySessionManager::UpdateSessionsCache

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 118 · prototype

```
void FDisasterRecoverySessionManager::UpdateSessionsCache()
```

[Разбор связанной реализации](symbols-0138.md#sym-137193)

Комментарий исходника

```
Reload the recovery info file, update the cached sessions and notify the modifications.
```

<a id="sym-137283"></a>

## FDisasterRecoverySessionManager::DiscardRepositories

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 121 · prototype

```
TFuture<TPair<bool,FText>> FDisasterRecoverySessionManager::DiscardRepositories(TArray<FGuid> RepositoryIds)
```

[Разбор связанной реализации](symbols-0138.md#sym-137212)

Комментарий исходника

```
Discard one or more session repositories. Discarding a repository is just like discarding the session because this manager always keeps one session per repository.
```

<a id="sym-137284"></a>

## FDisasterRecoverySessionManager::OnRecoverySessionStartup

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 124 · prototype

```
void FDisasterRecoverySessionManager::OnRecoverySessionStartup(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0138.md#sym-137234)

Комментарий исходника

```
Invoked when a recovery session is created (from scratch or from a recovery).
```

<a id="sym-137285"></a>

## FDisasterRecoverySessionManager::OnRecoverySessionShutdown

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 127 · prototype

```
void FDisasterRecoverySessionManager::OnRecoverySessionShutdown(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0138.md#sym-137237)

Комментарий исходника

```
Invoked when a recovery session is shut down normally.
```

<a id="sym-137286"></a>

## FDisasterRecoverySessionManager::OnSessionNotFoundInternal

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 130 · prototype

```
void FDisasterRecoverySessionManager::OnSessionNotFoundInternal(const FGuid & RepositoryId)
```

[Разбор связанной реализации](symbols-0138.md#sym-137239)

Комментарий исходника

```
Invokey when a session was not found on the server.
```

<a id="sym-137287"></a>

## FDisasterRecoverySessionManager::OnSessionRepositoriesDiscardedInternal

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 133 · prototype

```
void FDisasterRecoverySessionManager::OnSessionRepositoriesDiscardedInternal(const TArray<FGuid> & RepositoryIds)
```

[Разбор связанной реализации](symbols-0138.md#sym-137244)

Комментарий исходника

```
Invoked when a set of repositories were successfully discarded by this process.
```

<a id="sym-137288"></a>

## FDisasterRecoverySessionManager::OnSessionRepositoryMountedInternal

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 136 · prototype

```
void FDisasterRecoverySessionManager::OnSessionRepositoryMountedInternal(const FGuid & RepositoryId)
```

[Разбор связанной реализации](symbols-0138.md#sym-137250)

Комментарий исходника

```
Invokey when a repository was successfully mounted by this process.
```

<a id="sym-137289"></a>

## FDisasterRecoverySessionManager::OnSessionImportedInternal

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 139 · prototype

```
void FDisasterRecoverySessionManager::OnSessionImportedInternal(const TSharedRef<FDisasterRecoverySession> & ImportedSession)
```

[Разбор связанной реализации](symbols-0138.md#sym-137255)

Комментарий исходника

```
Invoked when a session was imported (the expected files found and copied).
```

<a id="sym-137290"></a>

## FDisasterRecoverySessionManager::GetSessionRepositoryRootDir

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 142 · prototype

```
FString FDisasterRecoverySessionManager::GetSessionRepositoryRootDir() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137256)

Комментарий исходника

```
Returns this client repository database root dir.
```

<a id="sym-137291"></a>

## FDisasterRecoverySessionManager::OnSessionRepositoryFilesModified

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 145 · prototype

```
void FDisasterRecoverySessionManager::OnSessionRepositoryFilesModified(const TArray<FFileChangeData> & InFileChanges)
```

[Разбор связанной реализации](symbols-0138.md#sym-137257)

Комментарий исходника

```
Invoked when a file in the session repository directory is modified. Monitor changes made to the recovery info file by other processes.
```

<a id="sym-137292"></a>

## FDisasterRecoverySessionManager::GetDisasterRecoveryInfoPath

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 148 · prototype

```
FString FDisasterRecoverySessionManager::GetDisasterRecoveryInfoPath() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137258)

Комментарий исходника

```
Returns the path to the directory contining the recovery info file.
```

<a id="sym-137293"></a>

## FDisasterRecoverySessionManager::GetDisasterRecoveryInfoFilename

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 151 · prototype

```
const TCHAR * FDisasterRecoverySessionManager::GetDisasterRecoveryInfoFilename() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137259)

Комментарий исходника

```
Returns the name of the recovery info file.
```

<a id="sym-137294"></a>

## FDisasterRecoverySessionManager::GetDisasterRecoveryInfoPathname

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 154 · prototype

```
FString FDisasterRecoverySessionManager::GetDisasterRecoveryInfoPathname() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137260)

Комментарий исходника

```
Returns the pathnname the recovery info file.
```

<a id="sym-137295"></a>

## FDisasterRecoverySessionManager::GetRecentSessionMaxCount

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 157 · prototype

```
int32 FDisasterRecoverySessionManager::GetRecentSessionMaxCount() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137261)

Комментарий исходника

```
Returns the number of 'recent' sessions to keep around for a given project.
```

<a id="sym-137296"></a>

## FDisasterRecoverySessionManager::GetImportedSessionMaxCount

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySessionManager.h, строка 160 · prototype

```
int32 FDisasterRecoverySessionManager::GetImportedSessionMaxCount() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137262)

Комментарий исходника

```
Returns the number of 'imported' sessions to keep around for a given project.
```

<a id="sym-137297"></a>

## UDisasterRecoverClientConfig::UDisasterRecoverClientConfig

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySettings.cpp, строка 5 · prototype

```
UDisasterRecoverClientConfig::UDisasterRecoverClientConfig()
```

Явное объявление · строки 5–5

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-137298"></a>

## UDisasterRecoverClientConfig::UDisasterRecoverClientConfig

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoverySettings.h, строка 12 · prototype

```
UDisasterRecoverClientConfig::UDisasterRecoverClientConfig()
```

Вхождение вызова · строки 12–12

```
12 В теле другой функции вызывается UDisasterRecoverClientConfig(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-137299"></a>

## DisasterRecoveryTasksUtil::GetAbortMessage

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 18 · function

```
FText DisasterRecoveryTasksUtil::GetAbortMessage()
```

Возвращает результат LOCTEXT с аргументами "TaskAborted", "Task aborted.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("TaskAborted", "Task aborted.")
```

<a id="sym-137300"></a>

## DisasterRecoveryTasksUtil::GetSystemErrorMessage

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 23 · function

```
FText DisasterRecoveryTasksUtil::GetSystemErrorMessage(EConcertResponseCode Code)
```

Возвращает результат LOCTEXT с аргументами "SystemError", "System error.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("SystemError", "System error.")
```

<a id="sym-137301"></a>

## FDisasterRecoveryTaskExecutor::FDisasterRecoveryTaskExecutor

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 31 · function

```
FDisasterRecoveryTaskExecutor::FDisasterRecoveryTaskExecutor()
```

AST · строки 31–34

```
33 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FDisasterRecoveryTaskExecutor::Tick), 0.0f)
```

<a id="sym-137302"></a>

## FDisasterRecoveryTaskExecutor::~FDisasterRecoveryTaskExecutor

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 36 · function

```
FDisasterRecoveryTaskExecutor::~FDisasterRecoveryTaskExecutor()
```

AST · строки 36–40

```
38 Вызывает FTSTicker::RemoveTicker(TickerHandle)
39 Вызывает Abort()
```

<a id="sym-137303"></a>

## FDisasterRecoveryTaskExecutor::Enqueue

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 42 · function

```
void FDisasterRecoveryTaskExecutor::Enqueue(TSharedPtr<FDisasterRecoveryTask> Task)
```

AST · строки 42–45

```
44 Вызывает Tasks.Add(MakeTuple(MoveTemp(Task), /*Started*/false))
```

<a id="sym-137304"></a>

## FDisasterRecoveryTaskExecutor::Tick

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 47 · function

```
bool FDisasterRecoveryTaskExecutor::Tick(float)
```

AST · строки 47–66

```
49 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FDisasterRecoveryTaskExecutor_Tick)
51 Если (Tasks.Num())
53   Если (!Tasks[0].Value)
55     Вызывает Tasks[0].Key->Start()
56     Записывает в Tasks[0].Value значение true
59   Если (Tasks[0].Key->Tick())
61     Вызывает Tasks.RemoveAt(0)
65 Возвращает true
```

<a id="sym-137305"></a>

## FDisasterRecoveryTaskExecutor::Abort

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 68 · function

```
void FDisasterRecoveryTaskExecutor::Abort()
```

AST · строки 68–75

```
70 Перебор — for (TPair<TSharedPtr<FDisasterRecoveryTask>, bool>& Task : Tasks)
72   Вызывает Task.Key->Abort()
74 Вызывает Tasks.Reset()
```

<a id="sym-137306"></a>

## FLookupDisasterRecoveryServerTask::FLookupDisasterRecoveryServerTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 78 · function

```
FLookupDisasterRecoveryServerTask::FLookupDisasterRecoveryServerTask(IConcertClientRef InClient,FString InServerName,TFunction<void (const FGuid &)> InServerFoundFn,TFunction<void (const FText &)> InReportErrorFn)
```

AST · строки 78–85

```
79 Инициализирует — : Client(MoveTemp(InClient)) , ServerName(MoveTemp(InServerName)) , OnServerFoundFn(MoveTemp(InServerFoundFn)) , OnErrorFn(MoveTemp(InReportErrorFn))
84 Вызывает Client->StartDiscovery()
```

<a id="sym-137307"></a>

## FLookupDisasterRecoveryServerTask::~FLookupDisasterRecoveryServerTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 87 · function

```
FLookupDisasterRecoveryServerTask::~FLookupDisasterRecoveryServerTask()
```

Передаёт управление Client->StopDiscovery без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает Client->StopDiscovery()
```

<a id="sym-137308"></a>

## FLookupDisasterRecoveryServerTask::Start

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 92 · function

```
void FLookupDisasterRecoveryServerTask::Start()
```

Передаёт управление UE_LOGF с аргументами LogDisasterRecovery, Verbose, "Looking up disaster recovery server...". Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "Looking up disaster recovery server...")
```

<a id="sym-137309"></a>

## FLookupDisasterRecoveryServerTask::Tick

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 97 · function

```
bool FLookupDisasterRecoveryServerTask::Tick()
```

AST · строки 97–111

```
99 Объявляет — TArray<FConcertServerInfo> Servers = Client->GetKnownServers();
100 Перебор — for (const FConcertServerInfo& ServerInfo : Servers)
102   Если (ServerInfo.ServerName == ServerName)
104     Вызывает OnServerFoundFn(ServerInfo.AdminEndpointId)
105     Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "...Looking up disaster recovery server -> Found")
106     Возвращает true
110 Возвращает false
```

<a id="sym-137310"></a>

## FLookupDisasterRecoveryServerTask::Abort

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 113 · function

```
void FLookupDisasterRecoveryServerTask::Abort()
```

AST · строки 113–116

```
115 Вызывает OnErrorFn(DisasterRecoveryTasksUtil::GetAbortMessage())
```

<a id="sym-137311"></a>

## FDisasterRecoveryFutureExecTask::FDisasterRecoveryFutureExecTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 119 · function

```
FDisasterRecoveryFutureExecTask::FDisasterRecoveryFutureExecTask(TFunction<void (const FText &)> InErrorOccurredFn)
```

AST · строки 119–123

```
120 Инициализирует — : OnErrorFn(MoveTemp(InErrorOccurredFn)) , FutureContinuationToken(MakeShared<uint8>(0))
122 Пустое тело функции.
```

<a id="sym-137312"></a>

## FDisasterRecoveryFutureExecTask::Tick

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 125 · function

```
bool FDisasterRecoveryFutureExecTask::Tick()
```

AST · строки 125–128

```
127 Возвращает bDone
```

<a id="sym-137313"></a>

## FDisasterRecoveryFutureExecTask::Abort

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 130 · function

```
void FDisasterRecoveryFutureExecTask::Abort()
```

AST · строки 130–137

```
132 Если (!bDone)
134   Вызывает OnErrorFn(DisasterRecoveryTasksUtil::GetAbortMessage())
135   Записывает в bDone значение true
```

<a id="sym-137314"></a>

## FMountDisasterRecoverySessionRepositoryTask::FMountDisasterRecoverySessionRepositoryTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 140 · function

```
FMountDisasterRecoverySessionRepositoryTask::FMountDisasterRecoverySessionRepositoryTask(TFunction<TFuture<FConcertAdmin_MountSessionRepositoryResponse> ()> InMountFn,TFunction<void ()> InRepositoryMountedFn,TFunction<void (const FText &)> InErrorOccurredFn)
```

AST · строки 140–145

```
141 Инициализирует — : FDisasterRecoveryFutureExecTask(MoveTemp(InErrorOccurredFn)) , MountFn(MoveTemp(InMountFn)) , OnRepositoryMountedFn(InRepositoryMountedFn)
144 Пустое тело функции.
```

<a id="sym-137315"></a>

## FMountDisasterRecoverySessionRepositoryTask::Start

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 147 · function

```
void FMountDisasterRecoverySessionRepositoryTask::Start()
```

AST · строки 147–179

```
149 Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "Mounting session repository...")
151 Объявляет — TWeakPtr<uint8> ExecutionToken = FutureContinuationToken;
152 Вызывает MountFn().Next([this, ExecutionToken](const FConcertAdmin_MountSessionRepositoryResponse& Response) { if (!ExecutionToken.IsValid()) // The task was deleted? { return; } else if (Response.ResponseCode != EConcertResponseCode::Success) { OnErrorFn(DisasterRecoveryTasksUtil::GetSystemErrorMessage(Response.ResponseCode)); } else if (Response.MountStatus == EConcertSessionRepositoryMountResponseCode::NotFound) { OnErrorFn(LOCTEXT("RepositoryNotFound", "Repository not found.")); } else if (Response.MountStatus == EConcertSessionRepositoryMountResponseCode::AlreadyMounted) { OnErrorFn(LOCTEXT("RepositoryAlreadyMounted", "Repository is locked by another process.")); } else { check(Response.MountStatus == EConcertSessionRepositoryMountResponseCode::Mounted); OnRepositoryMountedFn(); } UE_LOGF(LogDisasterRecovery, Verbose, "...Mounting session repository -> Succeeded"); bDone = true; // Will be reported on next Tick(). })
```

<a id="sym-137316"></a>

## FMountDisasterRecoverySessionRepositoryTask::Start::__anon79711c0d0102

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 153 · function

```
FMountDisasterRecoverySessionRepositoryTask::Start::__anon79711c0d0102(const FConcertAdmin_MountSessionRepositoryResponse& Response)
```

Лямбда AST · строки 153–178

```
152 Захват лямбды — [this, ExecutionToken]
154 Если (!ExecutionToken.IsValid())
156   Завершает вызов без значения
158 Иначе
158   Если (Response.ResponseCode != EConcertResponseCode::Success)
160     Вызывает OnErrorFn(DisasterRecoveryTasksUtil::GetSystemErrorMessage(Response.ResponseCode))
162   Иначе
162     Если (Response.MountStatus == EConcertSessionRepositoryMountResponseCode::NotFound)
164       Вызывает OnErrorFn(LOCTEXT("RepositoryNotFound", "Repository not found."))
166     Иначе
166       Если (Response.MountStatus == EConcertSessionRepositoryMountResponseCode::AlreadyMounted)
168         Вызывает OnErrorFn(LOCTEXT("RepositoryAlreadyMounted", "Repository is locked by another process."))
170       Иначе
172         Вызывает check(Response.MountStatus == EConcertSessionRepositoryMountResponseCode::Mounted)
173         Вызывает OnRepositoryMountedFn()
176 Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "...Mounting session repository -> Succeeded")
177 Записывает в bDone значение true
```

<a id="sym-137317"></a>

## FDiscardDisasterRecoveryRepositoriesTask::FDiscardDisasterRecoveryRepositoriesTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 182 · function

```
FDiscardDisasterRecoveryRepositoriesTask::FDiscardDisasterRecoveryRepositoriesTask(TFunction<TFuture<FConcertAdmin_DropSessionRepositoriesResponse> ()> InDiscardRepositoryFn,TFunction<void (const TArray<FGuid> &)> InDiscardedRepositoriesFn,TFunction<void (const FText &)> InErrorOccurredFn)
```

AST · строки 182–187

```
183 Инициализирует — : FDisasterRecoveryFutureExecTask(MoveTemp(InErrorOccurredFn)) , DropRepositoryFn(MoveTemp(InDiscardRepositoryFn)) , OnRepositoriesDiscardedFn(MoveTemp(InDiscardedRepositoriesFn))
186 Пустое тело функции.
```

<a id="sym-137318"></a>

## FDiscardDisasterRecoveryRepositoriesTask::Start

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 189 · function

```
void FDiscardDisasterRecoveryRepositoriesTask::Start()
```

AST · строки 189–213

```
191 Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "Discarding recovery sessions...")
193 Объявляет — TWeakPtr<uint8> ExecutionToken = FutureContinuationToken;
194 Вызывает DropRepositoryFn().Next([this, ExecutionToken](const FConcertAdmin_DropSessionRepositoriesResponse& Response) { if (!ExecutionToken.IsValid()) // The task was deleted? { return; } else if (Response.ResponseCode != EConcertResponseCode::Success) { OnErrorFn(DisasterRecoveryTasksUtil::GetSystemErrorMessage(Response.ResponseCode)); UE_LOGF(LogDisasterRecovery, Verbose, "...Discarding recovery sessions -> Failed"); } else { OnRepositoriesDiscardedFn(Response.DroppedRepositoryIds); UE_LOGF(LogDisasterRecovery, Verbose, "...Discarding recovery sessions -> Succeeded"); } bDone = true; // Will be reported on next Tick(). })
```

<a id="sym-137319"></a>

## FDiscardDisasterRecoveryRepositoriesTask::Start::__anon79711c0d0202

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 195 · function

```
FDiscardDisasterRecoveryRepositoriesTask::Start::__anon79711c0d0202(const FConcertAdmin_DropSessionRepositoriesResponse& Response)
```

Лямбда AST · строки 195–212

```
194 Захват лямбды — [this, ExecutionToken]
196 Если (!ExecutionToken.IsValid())
198   Завершает вызов без значения
200 Иначе
200   Если (Response.ResponseCode != EConcertResponseCode::Success)
202     Вызывает OnErrorFn(DisasterRecoveryTasksUtil::GetSystemErrorMessage(Response.ResponseCode))
203     Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "...Discarding recovery sessions -> Failed")
205   Иначе
207     Вызывает OnRepositoriesDiscardedFn(Response.DroppedRepositoryIds)
208     Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "...Discarding recovery sessions -> Succeeded")
211 Записывает в bDone значение true
```

<a id="sym-137320"></a>

## FLookupDisasterRecoverySessionIdTask::FLookupDisasterRecoverySessionIdTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 216 · function

```
FLookupDisasterRecoverySessionIdTask::FLookupDisasterRecoverySessionIdTask(TFunction<TFuture<FConcertAdmin_GetAllSessionsResponse> ()> InGetSessionsFn,FString SessionName,TFunction<void (const FGuid &)> InResultFn,TFunction<void (const FText &)> InErrorOccurredFn)
```

AST · строки 216–222

```
217 Инициализирует — : FDisasterRecoveryFutureExecTask(MoveTemp(InErrorOccurredFn)) , GetSessionsFn(MoveTemp(InGetSessionsFn)) , OnResultFn(MoveTemp(InResultFn)) , SessionName(MoveTemp(SessionName))
221 Пустое тело функции.
```

<a id="sym-137321"></a>

## FLookupDisasterRecoverySessionIdTask::Start

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 224 · function

```
void FLookupDisasterRecoverySessionIdTask::Start()
```

AST · строки 224–258

```
226 Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "Looking up recovery session '%ls'...", *SessionName)
228 Объявляет — TWeakPtr<uint8> ExecutionToken = FutureContinuationToken;
229 Вызывает GetSessionsFn().Next([this, ExecutionToken](const FConcertAdmin_GetAllSessionsResponse& Response) { if (!ExecutionToken.IsValid()) // The task was deleted? { return; } else if (Response.ResponseCode != EConcertResponseCode::Success) { OnErrorFn(DisasterRecoveryTasksUtil::GetSystemErrorMessage(Response.ResponseCode)); UE_LOGF(LogDisasterRecovery, Verbose, "...Looking up recovery session -> Failed"); } else if (const FConcertSessionInfo* ArchivedSession = Response.ArchivedSessions.FindByPredicate([this](const FConcertSessionInfo& MatchCandidate){ return MatchCandidate.SessionName == SessionName; })) { OnResultFn(ArchivedSession->SessionId); UE_LOGF(LogDisasterRecovery, Verbose, "...Looking up recovery session -> Found archive session ID %ls", *ArchivedSession->SessionId.ToString()); } else if (const FConcertSessionInfo* LiveSession = Response.LiveSessions.FindByPredicate([this](const FConcertSessionInfo& MatchCandidate){ return MatchCandidate.SessionName == SessionName; })) // The user live session? { OnResultFn(LiveSession->SessionId); UE_LOGF(LogDisasterRecovery, Verbose, "...Looking up recovery session -> Found live session ID %ls", *LiveSession->SessionId.ToString()); } else { UE_LOGF(LogDisasterRecovery, Verbose, "...Looking up recovery session -> Not found"); OnResultFn(FGuid()); // Not found -> Report an invalid Guid. } bDone = true; // Will be reported on next Tick(). })
```

<a id="sym-137322"></a>

## FLookupDisasterRecoverySessionIdTask::Start::__anon79711c0d0302

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 230 · function

```
FLookupDisasterRecoverySessionIdTask::Start::__anon79711c0d0302(const FConcertAdmin_GetAllSessionsResponse& Response)
```

Лямбда AST · строки 230–257

```
229 Захват лямбды — [this, ExecutionToken]
231 Если (!ExecutionToken.IsValid())
233   Завершает вызов без значения
235 Иначе
235   Если (Response.ResponseCode != EConcertResponseCode::Success)
237     Вызывает OnErrorFn(DisasterRecoveryTasksUtil::GetSystemErrorMessage(Response.ResponseCode))
238     Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "...Looking up recovery session -> Failed")
240   Иначе
240     Если (const FConcertSessionInfo* ArchivedSession = Response.ArchivedSessions.FindByPredicate([this](const FConcertSessionInfo& MatchCandidate){ return MatchCandidate.SessionName == SessionName; }))
242       Вызывает OnResultFn(ArchivedSession->SessionId)
243       Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "...Looking up recovery session -> Found archive session ID %ls", *ArchivedSession->SessionId.ToString())
245     Иначе
245       Если (const FConcertSessionInfo* LiveSession = Response.LiveSessions.FindByPredicate([this](const FConcertSessionInfo& MatchCandidate){ return MatchCandidate.SessionName == SessionName; }))
247         Вызывает OnResultFn(LiveSession->SessionId)
248         Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "...Looking up recovery session -> Found live session ID %ls", *LiveSession->SessionId.ToString())
250       Иначе
252         Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "...Looking up recovery session -> Not found")
253         Вызывает OnResultFn(FGuid())
256 Записывает в bDone значение true
```

<a id="sym-137323"></a>

## FLookupDisasterRecoverySessionIdTask::Start::__anon79711c0d0302::__anon79711c0d0402

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 240 · function

```
FLookupDisasterRecoverySessionIdTask::Start::__anon79711c0d0302::__anon79711c0d0402(const FConcertSessionInfo& MatchCandidate)
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — [this]
240 Возвращает MatchCandidate.SessionName == SessionName
```

<a id="sym-137324"></a>

## FLookupDisasterRecoverySessionIdTask::Start::__anon79711c0d0302::__anon79711c0d0502

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 245 · function

```
FLookupDisasterRecoverySessionIdTask::Start::__anon79711c0d0302::__anon79711c0d0502(const FConcertSessionInfo& MatchCandidate)
```

Лямбда AST · строки 245–245

```
245 Захват лямбды — [this]
245 Возвращает MatchCandidate.SessionName == SessionName
```

<a id="sym-137325"></a>

## FCreateAndJoinDisasterRecoverySessionTask::FCreateAndJoinDisasterRecoverySessionTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 261 · function

```
FCreateAndJoinDisasterRecoverySessionTask::FCreateAndJoinDisasterRecoverySessionTask(TFunction<TFuture<EConcertResponseCode> ()> InCreateAndJoinFn,TSharedPtr<IConcertSyncClient> InSyncClient,FString InSessionName,TFunction<void ()> InSessionJoined,TFunction<void (const FText &)> InErrorOccurredFn)
```

AST · строки 261–269

```
262 Инициализирует — : FDisasterRecoveryFutureExecTask(MoveTemp(InErrorOccurredFn)) , CreateAndJoinFn(MoveTemp(InCreateAndJoinFn)) , SyncClient(MoveTemp(InSyncClient)) , SessionName(MoveTemp(InSessionName)) , OnSessionJoinedFn(MoveTemp(InSessionJoined))
268 Вызывает SyncClient->GetConcertClient()->OnSessionConnectionChanged().AddRaw(this, &FCreateAndJoinDisasterRecoverySessionTask::OnSessionConnectionChanged)
```

<a id="sym-137326"></a>

## FCreateAndJoinDisasterRecoverySessionTask::~FCreateAndJoinDisasterRecoverySessionTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 271 · function

```
FCreateAndJoinDisasterRecoverySessionTask::~FCreateAndJoinDisasterRecoverySessionTask()
```

AST · строки 271–278

```
273 Вызывает SyncClient->GetConcertClient()->OnSessionConnectionChanged().RemoveAll(this)
274 Если (TSharedPtr<IConcertClientWorkspace> Workspace = SyncClient->GetWorkspace())
276   Вызывает Workspace->OnWorkspaceSynchronized().RemoveAll(this)
```

<a id="sym-137327"></a>

## FCreateAndJoinDisasterRecoverySessionTask::Start

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 280 · function

```
void FCreateAndJoinDisasterRecoverySessionTask::Start()
```

AST · строки 280–301

```
282 Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "Creating/Restoring session '%ls'...", *SessionName)
284 Объявляет — TWeakPtr<uint8> ExecutionToken = FutureContinuationToken;
285 Вызывает CreateAndJoinFn().Next([this, ExecutionToken](EConcertResponseCode Response) { if (!ExecutionToken.IsValid()) // The task was deleted? { return; } else if (Response != EConcertResponseCode::Success) { if (!bDone) // Ensure the task is not already done from a cancellation. { OnErrorFn(DisasterRecoveryTasksUtil::GetSystemErrorMessage(Response)); bDone = true; UE_LOGF(LogDisasterRecovery, Warning, "Failed to create or restore session %ls. Disaster recovery will not be enabled for this session.", *SessionName); } } })
```

<a id="sym-137328"></a>

## FCreateAndJoinDisasterRecoverySessionTask::Start::__anon79711c0d0602

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 286 · function

```
FCreateAndJoinDisasterRecoverySessionTask::Start::__anon79711c0d0602(EConcertResponseCode Response)
```

Лямбда AST · строки 286–300

```
285 Захват лямбды — [this, ExecutionToken]
287 Если (!ExecutionToken.IsValid())
289   Завершает вызов без значения
291 Иначе
291   Если (Response != EConcertResponseCode::Success)
293     Если (!bDone)
295       Вызывает OnErrorFn(DisasterRecoveryTasksUtil::GetSystemErrorMessage(Response))
296       Записывает в bDone значение true
297       Вызывает UE_LOGF(LogDisasterRecovery, Warning, "Failed to create or restore session %ls. Disaster recovery will not be enabled for this session.", *SessionName)
```

<a id="sym-137329"></a>

## FCreateAndJoinDisasterRecoverySessionTask::Tick

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 303 · function

```
bool FCreateAndJoinDisasterRecoverySessionTask::Tick()
```

AST · строки 303–315

```
305 Если (bWorkspaceSynchronized)
307   Если (LoopCountSinceWorkspaceSync++ > 0)
309     Вызывает OnSessionJoinedFn()
310     Записывает в bDone значение true
311     Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "...Creating/Restoring session '%ls' -> Succeeded", *SessionName)
314 Возвращает FDisasterRecoveryFutureExecTask::Tick()
```

<a id="sym-137330"></a>

## FCreateAndJoinDisasterRecoverySessionTask::OnSessionConnectionChanged

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 317 · function

```
void FCreateAndJoinDisasterRecoverySessionTask::OnSessionConnectionChanged(IConcertClientSession & Session,EConcertConnectionStatus Status)
```

AST · строки 317–337

```
320 Если (Session.GetSessionInfo().SessionName != SessionName)
322   Завершает вызов без значения
324 Иначе
324   Если (Status == EConcertConnectionStatus::Connected)
326     Вызывает SyncClient->GetWorkspace()->OnWorkspaceSynchronized().AddRaw(this, &FCreateAndJoinDisasterRecoverySessionTask::OnWorkspaceSynchronized)
328   Иначе
328     Если (Status == EConcertConnectionStatus::Disconnected)
330       Если (!bDone)
332         Вызывает OnErrorFn(FText::Format(LOCTEXT("FailToJoinSession", "Failed to join the recovery session {0}."), FText::AsCultureInvariant(SessionName)))
333         Записывает в bDone значение true
334         Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "...Creating/Restoring session '%ls' -> Failed (Disconnected)", *SessionName)
```

<a id="sym-137331"></a>

## FCreateAndJoinDisasterRecoverySessionTask::OnWorkspaceSynchronized

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 339 · function

```
void FCreateAndJoinDisasterRecoverySessionTask::OnWorkspaceSynchronized()
```

AST · строки 339–343

```
341 Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "Recovery session workspace synched")
342 Записывает в bWorkspaceSynchronized значение true
```

<a id="sym-137332"></a>

## FFindRecoverableDisasterRecoverySessionTask::FFindRecoverableDisasterRecoverySessionTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 346 · function

```
FFindRecoverableDisasterRecoverySessionTask::FFindRecoverableDisasterRecoverySessionTask(IConcertClientRef InClient,TFunction<FGuid ()> InGetServerAdminEndpointId,TArray<TSharedPtr<FDisasterRecoverySession>> InCandidates,TFunction<void (TSharedPtr<FDisasterRecoverySession>)> OnCandidateSearchResult,TFunction<void (const FText &)> InErrorOccurredFn)
```

AST · строки 346–354

```
347 Инициализирует — : Client(MoveTemp(InClient)) , GetServerAdminEndpointIdFn(MoveTemp(InGetServerAdminEndpointId)) , Candidates(MoveTemp(InCandidates)) , OnCandidateSearchResultFn(MoveTemp(OnCandidateSearchResult)) , OnErrorFn(MoveTemp(InErrorOccurredFn)) , ExecutionToken(MakeShared<uint8>(0))
353 Пустое тело функции.
```

<a id="sym-137333"></a>

## FFindRecoverableDisasterRecoverySessionTask::Start

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 356 · function

```
void FFindRecoverableDisasterRecoverySessionTask::Start()
```

Передаёт управление UE_LOGF с аргументами LogDisasterRecovery, Verbose, "Looking up a recoverable session...". Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "Looking up a recoverable session...")
```

<a id="sym-137334"></a>

## FFindRecoverableDisasterRecoverySessionTask::Tick

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 361 · function

```
bool FFindRecoverableDisasterRecoverySessionTask::Tick()
```

AST · строки 361–464

```
365 Если (!CurrentCandidate)
367   Если (!Candidates.Num())
369     Вызывает OnCandidateSearchResultFn(nullptr)
370     Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "...Looking up a recoverable session -> All candidates were eliminated")
371     Возвращает true
374   Записывает в CurrentCandidate значение Candidates.Last()
375   Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "Evaluating candidate session '%ls'.", *CurrentCandidate->SessionName)
377   Объявляет — TWeakPtr<uint8> Token = ExecutionToken;
378   Записывает в MountingTask значение MakeUnique<FMountDisasterRecoverySessionRepositoryTask>( [this]() { return Client->MountSessionRepository(GetServerAdminEndpointIdFn(), CurrentCandidate->RepositoryRootDir, CurrentCandidate->RepositoryId, /*bCreateIfNotExist*/false, /*bAsDefault*/false); }, [this, Token]() { if (Token.IsValid()) { bMounted = true; } }, [this, Token](const FText&) { if (Token.IsValid()) { bMounted = false; } })
383   Вызывает MountingTask->Start()
385 Иначе
385   Если (MountingTask)
387     Если (MountingTask->Tick())
389       Вызывает MountingTask.Reset()
390       Если (bMounted)
392         Объявляет — TWeakPtr<uint8> Token = ExecutionToken;
393         Записывает в SearchingSessionIdTask значение MakeUnique<FLookupDisasterRecoverySessionIdTask>( [this](){ return Client->GetServerSessions(GetServerAdminEndpointIdFn()); }, Candidates.Last()->SessionName, [this, Token](const FGuid& ResultSessionId) { if (Token.IsValid()) { SessionId = ResultSessionId; } }, // Search result. The ID might be valid (found) or invalid (not found). [this, Token](const FText&) { if (Token.IsValid()) { SessionId.Invalidate(); } })
399         Вызывает SearchingSessionIdTask->Start()
401       Иначе
403         Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "Eliminated candidate session '%ls'. Failed to mount the session repository.", *CurrentCandidate->SessionName)
404         Вызывает Candidates.Pop()
405         Вызывает CurrentCandidate.Reset()
409   Иначе
409     Если (SearchingSessionIdTask)
411       Если (SearchingSessionIdTask->Tick())
413         Вызывает SearchingSessionIdTask.Reset()
414         Если (SessionId.IsValid())
416           Записывает в ActivityStream значение MakeShared<FConcertActivityStream>(Client, GetServerAdminEndpointIdFn(), SessionId, /*bInIncludeActivityDetails*/true)
418         Иначе
420           Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "Eliminated candidate session '%ls'. Failed to find the session files.", *CurrentCandidate->SessionName)
421           Вызывает Candidates.Pop()
422           Вызывает CurrentCandidate.Reset()
426     Иначе
426       Если (ActivityStream)
428         Объявляет — int32 ReadCount;
429         Объявляет — FText ErrorMsg;
430         Объявляет — bool bEndOfStreamOrError = ActivityStream->Read(Activities, ReadCount, ErrorMsg);
432         Если (ReadCount > 0)
434           Перебор — for (const TSharedPtr<FConcertSessionActivity>& Activity : Activities)
436             Если (!Activity->Activity.bIgnored)
438               Вызывает OnCandidateSearchResultFn(CurrentCandidate)
439               Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "...Looking up a recoverable session -> Found recoverable session '%ls' among the candidates", *CurrentCandidate->SessionName)
440               Возвращает true
443           Вызывает Activities.Reset()
446         Если (bEndOfStreamOrError)
448           Если (ErrorMsg.IsEmpty())
450             Вызывает UE_LOGF(LogDisasterRecovery, Verbose, "Eliminated candidate session %ls. No recoverable activities available.", *CurrentCandidate->SessionName)
452           Иначе
454             Вызывает UE_LOGF(LogDisasterRecovery, Warning, "Eliminated candidate session %ls. Reason: %ls", *CurrentCandidate->SessionName, *ErrorMsg.ToString())
457           Вызывает Candidates.Pop()
458           Вызывает ActivityStream.Reset()
459           Вызывает CurrentCandidate.Reset()
463 Возвращает false
```

<a id="sym-137335"></a>

## FFindRecoverableDisasterRecoverySessionTask::Tick::__anon79711c0d0702

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 379 · function

```
FFindRecoverableDisasterRecoverySessionTask::Tick::__anon79711c0d0702()
```

Лямбда AST · строки 379–379

```
379 Захват лямбды — [this]
379 Возвращает Client->MountSessionRepository(GetServerAdminEndpointIdFn(), CurrentCandidate->RepositoryRootDir, CurrentCandidate->RepositoryId, /*bCreateIfNotExist*/false, /*bAsDefault*/false)
```

<a id="sym-137336"></a>

## FFindRecoverableDisasterRecoverySessionTask::Tick::__anon79711c0d0802

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 380 · function

```
FFindRecoverableDisasterRecoverySessionTask::Tick::__anon79711c0d0802()
```

Лямбда AST · строки 380–380

```
380 Захват лямбды — [this, Token]
380 Если (Token.IsValid())
380   Записывает в bMounted значение true
```

<a id="sym-137337"></a>

## FFindRecoverableDisasterRecoverySessionTask::Tick::__anon79711c0d0902

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 381 · function

```
FFindRecoverableDisasterRecoverySessionTask::Tick::__anon79711c0d0902(const FText&)
```

Лямбда AST · строки 381–381

```
381 Захват лямбды — [this, Token]
381 Если (Token.IsValid())
381   Записывает в bMounted значение false
```

<a id="sym-137338"></a>

## FFindRecoverableDisasterRecoverySessionTask::Tick::__anon79711c0d0a02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 394 · function

```
FFindRecoverableDisasterRecoverySessionTask::Tick::__anon79711c0d0a02()
```

Лямбда AST · строки 394–394

```
394 Захват лямбды — [this]
394 Возвращает Client->GetServerSessions(GetServerAdminEndpointIdFn())
```

<a id="sym-137339"></a>

## FFindRecoverableDisasterRecoverySessionTask::Tick::__anon79711c0d0b02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 396 · function

```
FFindRecoverableDisasterRecoverySessionTask::Tick::__anon79711c0d0b02(const FGuid& ResultSessionId)
```

Лямбда AST · строки 396–396

```
396 Захват лямбды — [this, Token]
396 Если (Token.IsValid())
396   Записывает в SessionId значение ResultSessionId
```

<a id="sym-137340"></a>

## FFindRecoverableDisasterRecoverySessionTask::Tick::__anon79711c0d0c02

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 397 · function

```
FFindRecoverableDisasterRecoverySessionTask::Tick::__anon79711c0d0c02(const FText&)
```

Лямбда AST · строки 397–397

```
397 Захват лямбды — [this, Token]
397 Если (Token.IsValid())
397   Вызывает SessionId.Invalidate()
```

<a id="sym-137341"></a>

## FFindRecoverableDisasterRecoverySessionTask::Abort

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.cpp, строка 466 · function

```
void FFindRecoverableDisasterRecoverySessionTask::Abort()
```

AST · строки 466–469

```
468 Вызывает OnErrorFn(DisasterRecoveryTasksUtil::GetAbortMessage())
```

<a id="sym-137342"></a>

## FDisasterRecoveryTask::~FDisasterRecoveryTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 29 · prototype

```
FDisasterRecoveryTask::~FDisasterRecoveryTask()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-137343"></a>

## FDisasterRecoveryTask::Start

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 32 · function

```
void FDisasterRecoveryTask::Start()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-137344"></a>

## FDisasterRecoveryTask::Tick

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 35 · function

```
bool FDisasterRecoveryTask::Tick()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-137345"></a>

## FDisasterRecoveryTask::Abort

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 38 · prototype

```
void FDisasterRecoveryTask::Abort()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-137346"></a>

## FDisasterRecoveryTaskExecutor::FDisasterRecoveryTaskExecutor

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 49 · prototype

```
FDisasterRecoveryTaskExecutor::FDisasterRecoveryTaskExecutor()
```

[Разбор связанной реализации](symbols-0138.md#sym-137301)

Комментарий исходника

```
Construct the executor.
```

<a id="sym-137347"></a>

## FDisasterRecoveryTaskExecutor::~FDisasterRecoveryTaskExecutor

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 52 · prototype

```
FDisasterRecoveryTaskExecutor::~FDisasterRecoveryTaskExecutor()
```

[Разбор связанной реализации](symbols-0138.md#sym-137302)

Комментарий исходника

```
Destruct the executor and abort all tasks.
```

<a id="sym-137348"></a>

## FDisasterRecoveryTaskExecutor::Enqueue

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 55 · prototype

```
void FDisasterRecoveryTaskExecutor::Enqueue(TSharedPtr<FDisasterRecoveryTask> Task)
```

[Разбор связанной реализации](symbols-0138.md#sym-137303)

Комментарий исходника

```
Schedule a task for execution, addind it at the end of the queue. The task will start only when previous tasks completed.
```

<a id="sym-137349"></a>

## FDisasterRecoveryTaskExecutor::Abort

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 58 · prototype

```
void FDisasterRecoveryTaskExecutor::Abort()
```

[Разбор связанной реализации](symbols-0138.md#sym-137305)

Комментарий исходника

```
Abort all executor tasks.
```

<a id="sym-137350"></a>

## FDisasterRecoveryTaskExecutor::Tick

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 62 · prototype

```
bool FDisasterRecoveryTaskExecutor::Tick(float)
```

[Разбор связанной реализации](symbols-0138.md#sym-137304)

Комментарий исходника

```
Tick the executor tasks.
```

<a id="sym-137351"></a>

## FLookupDisasterRecoveryServerTask::FLookupDisasterRecoveryServerTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 75 · prototype

```
FLookupDisasterRecoveryServerTask::FLookupDisasterRecoveryServerTask(IConcertClientRef InClient,FString InServerName,TFunction<void (const FGuid &)> InServerFoundFn,TFunction<void (const FText &)> InErrorOccurredFn)
```

[Разбор связанной реализации](symbols-0138.md#sym-137306)

<a id="sym-137352"></a>

## FLookupDisasterRecoveryServerTask::~FLookupDisasterRecoveryServerTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 76 · prototype

```
FLookupDisasterRecoveryServerTask::~FLookupDisasterRecoveryServerTask()
```

[Разбор связанной реализации](symbols-0138.md#sym-137307)

<a id="sym-137353"></a>

## FLookupDisasterRecoveryServerTask::Start

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 77 · prototype

```
void FLookupDisasterRecoveryServerTask::Start()
```

[Разбор связанной реализации](symbols-0138.md#sym-137308)

<a id="sym-137354"></a>

## FLookupDisasterRecoveryServerTask::Tick

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 78 · prototype

```
bool FLookupDisasterRecoveryServerTask::Tick()
```

[Разбор связанной реализации](symbols-0138.md#sym-137309)

<a id="sym-137355"></a>

## FLookupDisasterRecoveryServerTask::Abort

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 79 · prototype

```
void FLookupDisasterRecoveryServerTask::Abort()
```

[Разбор связанной реализации](symbols-0138.md#sym-137310)

<a id="sym-137356"></a>

## FDisasterRecoveryFutureExecTask::FDisasterRecoveryFutureExecTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 95 · prototype

```
FDisasterRecoveryFutureExecTask::FDisasterRecoveryFutureExecTask(TFunction<void (const FText &)> InErrorOccurredFn)
```

[Разбор связанной реализации](symbols-0138.md#sym-137311)

<a id="sym-137357"></a>

## FDisasterRecoveryFutureExecTask::Tick

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 96 · prototype

```
bool FDisasterRecoveryFutureExecTask::Tick()
```

[Разбор связанной реализации](symbols-0138.md#sym-137312)

<a id="sym-137358"></a>

## FDisasterRecoveryFutureExecTask::Abort

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 97 · prototype

```
void FDisasterRecoveryFutureExecTask::Abort()
```

[Разбор связанной реализации](symbols-0138.md#sym-137313)

<a id="sym-137359"></a>

## FMountDisasterRecoverySessionRepositoryTask::FMountDisasterRecoverySessionRepositoryTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 111 · prototype

```
FMountDisasterRecoverySessionRepositoryTask::FMountDisasterRecoverySessionRepositoryTask(TFunction<TFuture<FConcertAdmin_MountSessionRepositoryResponse> ()> InMountFn,TFunction<void ()> InRepositoryMountedFn,TFunction<void (const FText &)> InErrorOccurredFn)
```

[Разбор связанной реализации](symbols-0138.md#sym-137314)

<a id="sym-137360"></a>

## FMountDisasterRecoverySessionRepositoryTask::Start

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 112 · prototype

```
void FMountDisasterRecoverySessionRepositoryTask::Start()
```

[Разбор связанной реализации](symbols-0138.md#sym-137315)

<a id="sym-137361"></a>

## FDiscardDisasterRecoveryRepositoriesTask::FDiscardDisasterRecoveryRepositoriesTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 125 · prototype

```
FDiscardDisasterRecoveryRepositoriesTask::FDiscardDisasterRecoveryRepositoriesTask(TFunction<TFuture<FConcertAdmin_DropSessionRepositoriesResponse> ()> InDropRepositoryFn,TFunction<void (const TArray<FGuid> &)> InRepositoriesDiscardedFn,TFunction<void (const FText &)> InErrorOccurredFn)
```

[Разбор связанной реализации](symbols-0138.md#sym-137317)

<a id="sym-137362"></a>

## FDiscardDisasterRecoveryRepositoriesTask::Start

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 126 · prototype

```
void FDiscardDisasterRecoveryRepositoriesTask::Start()
```

[Разбор связанной реализации](symbols-0138.md#sym-137318)

<a id="sym-137363"></a>

## FLookupDisasterRecoverySessionIdTask::FLookupDisasterRecoverySessionIdTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 139 · prototype

```
FLookupDisasterRecoverySessionIdTask::FLookupDisasterRecoverySessionIdTask(TFunction<TFuture<FConcertAdmin_GetAllSessionsResponse> ()> InGetSessionsFn,FString SessionName,TFunction<void (const FGuid &)> OnResultFn,TFunction<void (const FText &)> InErrorOccurredFn)
```

[Разбор связанной реализации](symbols-0138.md#sym-137320)

<a id="sym-137364"></a>

## FLookupDisasterRecoverySessionIdTask::Start

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 140 · prototype

```
void FLookupDisasterRecoverySessionIdTask::Start()
```

[Разбор связанной реализации](symbols-0138.md#sym-137321)

<a id="sym-137365"></a>

## FCreateAndJoinDisasterRecoverySessionTask::FCreateAndJoinDisasterRecoverySessionTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 162 · prototype

```
FCreateAndJoinDisasterRecoverySessionTask::FCreateAndJoinDisasterRecoverySessionTask(TFunction<TFuture<EConcertResponseCode> ()> InCreateAndJoinFn,TSharedPtr<IConcertSyncClient> InSyncClient,FString InSessionName,TFunction<void ()> InOnSessionJoined,TFunction<void (const FText &)> InOnErrorFn)
```

[Разбор связанной реализации](symbols-0138.md#sym-137325)

Комментарий исходника

```
Constructs the task.
@param InCreateAndJoinFn The opaque function invoked on Start() to create the session. Expected to be IConcertClient::CreateSession() or IConcertClient::RestoreSession().
@param InSyncClient The disaster recovery sync client used to create/restore the session.
@param InSessionName The session name to create.
@param InOnSessionJoined Callback invoked when the session is created and joined.
@param InOnErrorFn The callback invoked if an error occurred (with the corresponding message) during the execution of the task or if it was aborted.
```

<a id="sym-137366"></a>

## FCreateAndJoinDisasterRecoverySessionTask::~FCreateAndJoinDisasterRecoverySessionTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 163 · prototype

```
FCreateAndJoinDisasterRecoverySessionTask::~FCreateAndJoinDisasterRecoverySessionTask()
```

[Разбор связанной реализации](symbols-0138.md#sym-137326)

<a id="sym-137367"></a>

## FCreateAndJoinDisasterRecoverySessionTask::Start

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 164 · prototype

```
void FCreateAndJoinDisasterRecoverySessionTask::Start()
```

[Разбор связанной реализации](symbols-0138.md#sym-137327)

<a id="sym-137368"></a>

## FCreateAndJoinDisasterRecoverySessionTask::Tick

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 165 · prototype

```
bool FCreateAndJoinDisasterRecoverySessionTask::Tick()
```

[Разбор связанной реализации](symbols-0138.md#sym-137329)

<a id="sym-137369"></a>

## FCreateAndJoinDisasterRecoverySessionTask::OnSessionConnectionChanged

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 168 · prototype

```
void FCreateAndJoinDisasterRecoverySessionTask::OnSessionConnectionChanged(IConcertClientSession & Session,EConcertConnectionStatus Status)
```

[Разбор связанной реализации](symbols-0138.md#sym-137330)

<a id="sym-137370"></a>

## FCreateAndJoinDisasterRecoverySessionTask::OnWorkspaceSynchronized

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 169 · prototype

```
void FCreateAndJoinDisasterRecoverySessionTask::OnWorkspaceSynchronized()
```

[Разбор связанной реализации](symbols-0138.md#sym-137331)

<a id="sym-137371"></a>

## FFindRecoverableDisasterRecoverySessionTask::FFindRecoverableDisasterRecoverySessionTask

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 195 · prototype

```
FFindRecoverableDisasterRecoverySessionTask::FFindRecoverableDisasterRecoverySessionTask(IConcertClientRef InClient,TFunction<FGuid ()> InGetServerAdminEndpointId,TArray<TSharedPtr<FDisasterRecoverySession>> InCandidates,TFunction<void (TSharedPtr<FDisasterRecoverySession>)> InOnResult,TFunction<void (const FText &)> InOnErrorFn)
```

[Разбор связанной реализации](symbols-0138.md#sym-137332)

Комментарий исходника

```
Constructs the task.
@param InClient The disaster recovery Concert sync client.
@param InGetServerAdminEndpointId A function returing the disaster recovery server admin endpoint ID.
@param InCandidates The list of candidate sessions to evaluate.
@param InOnResult The callback invoked when a candidate if found (parameter not null) or when all candidates were eliminated (parameter null).
@param InOnErrorFn The callback invoked if an error occurred (with the corresponding message) during the execution of the task or if it was aborted.
```

<a id="sym-137372"></a>

## FFindRecoverableDisasterRecoverySessionTask::Start

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 196 · prototype

```
void FFindRecoverableDisasterRecoverySessionTask::Start()
```

[Разбор связанной реализации](symbols-0138.md#sym-137333)

<a id="sym-137373"></a>

## FFindRecoverableDisasterRecoverySessionTask::Tick

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 197 · prototype

```
bool FFindRecoverableDisasterRecoverySessionTask::Tick()
```

[Разбор связанной реализации](symbols-0138.md#sym-137334)

<a id="sym-137374"></a>

## FFindRecoverableDisasterRecoverySessionTask::Abort

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryTasks.h, строка 198 · prototype

```
void FFindRecoverableDisasterRecoverySessionTask::Abort()
```

[Разбор связанной реализации](symbols-0138.md#sym-137341)

<a id="sym-137375"></a>

## DisasterRecoveryUtil::GetSettingsContainerName

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryUtil.h, строка 10 · function

```
FName DisasterRecoveryUtil::GetSettingsContainerName()
```

AST · строки 10–10

```
10 Возвращает "Project"
```

<a id="sym-137376"></a>

## DisasterRecoveryUtil::GetSettingsCategoryName

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryUtil.h, строка 13 · function

```
FName DisasterRecoveryUtil::GetSettingsCategoryName()
```

AST · строки 13–13

```
13 Возвращает "Plugins"
```

<a id="sym-137377"></a>

## DisasterRecoveryUtil::GetSettingsSectionName

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/DisasterRecoveryUtil.h, строка 16 · function

```
FName DisasterRecoveryUtil::GetSettingsSectionName()
```

AST · строки 16–16

```
16 Возвращает "Disaster Recovery"
```

<a id="sym-137378"></a>

## FDisasterRecoverySessionTreeNode::FDisasterRecoverySessionTreeNode

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 42 · function

```
FDisasterRecoverySessionTreeNode::FDisasterRecoverySessionTreeNode(FText InCategoryName)
```

AST · строки 42–42

```
42 Инициализирует — : CategoryName(MoveTemp(InCategoryName))
42 Пустое тело функции.
```

<a id="sym-137379"></a>

## FDisasterRecoverySessionTreeNode::FDisasterRecoverySessionTreeNode

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 43 · function

```
FDisasterRecoverySessionTreeNode::FDisasterRecoverySessionTreeNode(TSharedPtr<FDisasterRecoverySession> InSession)
```

AST · строки 43–43

```
43 Инициализирует — : Session(MoveTemp(InSession))
43 Пустое тело функции.
```

<a id="sym-137380"></a>

## FDisasterRecoverySessionTreeNode::IsCategoryNode

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 46 · function

```
bool FDisasterRecoverySessionTreeNode::IsCategoryNode() const
```

Результат определяет оператор == для левого операнда Session и правого операнда nullptr.

AST · строки 46–46

```
46 Возвращает Session == nullptr
```

<a id="sym-137381"></a>

## FDisasterRecoverySessionTreeNode::GetCategoryName

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 47 · function

```
FText FDisasterRecoverySessionTreeNode::GetCategoryName() const
```

AST · строки 47–47

```
47 Возвращает CategoryName
```

<a id="sym-137382"></a>

## FDisasterRecoverySessionTreeNode::IsSessionNode

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 50 · function

```
bool FDisasterRecoverySessionTreeNode::IsSessionNode() const
```

Результат определяет оператор != для левого операнда Session и правого операнда nullptr.

AST · строки 50–50

```
50 Возвращает Session != nullptr
```

<a id="sym-137383"></a>

## FDisasterRecoverySessionTreeNode::GetSession

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 51 · function

```
TSharedPtr<FDisasterRecoverySession> FDisasterRecoverySessionTreeNode::GetSession()
```

AST · строки 51–51

```
51 Возвращает Session
```

<a id="sym-137384"></a>

## FDisasterRecoverySessionTreeNode::GetChildren

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 52 · function

```
const TArray<TSharedPtr<FDisasterRecoverySessionTreeNode>> & FDisasterRecoverySessionTreeNode::GetChildren() const
```

Границы Ctags · строки 52–52

```
52 Возвращает Children
```

<a id="sym-137385"></a>

## FDisasterRecoverySessionTreeNode::AddChild

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 53 · function

```
void FDisasterRecoverySessionTreeNode::AddChild(TSharedPtr<FDisasterRecoverySessionTreeNode> Child)
```

Передаёт управление Children.Add с аргументами Child. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает Children.Add(Child)
```

<a id="sym-137386"></a>

## FDisasterRecoverySessionTreeNode::RemoveChild

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 54 · function

```
bool FDisasterRecoverySessionTreeNode::RemoveChild(const FGuid & RepositoryId)
```

AST · строки 54–54

```
54 Возвращает Children.RemoveAll([&RepositoryId](const TSharedPtr<FDisasterRecoverySessionTreeNode>& Candidate) { return Candidate->GetSession()->RepositoryId == RepositoryId; }) > 0
```

<a id="sym-137387"></a>

## FDisasterRecoverySessionTreeNode::RemoveChild::__anon086426390102

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 54 · function

```
FDisasterRecoverySessionTreeNode::RemoveChild::__anon086426390102(const TSharedPtr<FDisasterRecoverySessionTreeNode>& Candidate)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [&RepositoryId]
54 Возвращает Candidate->GetSession()->RepositoryId == RepositoryId
```

<a id="sym-137388"></a>

## FDisasterRecoverySessionTreeNode::FindChild

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 55 · function

```
TSharedPtr<FDisasterRecoverySessionTreeNode> FDisasterRecoverySessionTreeNode::FindChild(const FDisasterRecoverySession & DesiredChild) const
```

AST · строки 55–63

```
57 Объявляет — TSharedPtr<FDisasterRecoverySessionTreeNode> Child;
58 Если (const TSharedPtr<FDisasterRecoverySessionTreeNode>* Node = Children.FindByPredicate([&DesiredChild](const TSharedPtr<FDisasterRecoverySessionTreeNode>& MatchCandidate) { return DesiredChild.RepositoryId == MatchCandidate->GetSession()->RepositoryId; }))
60   Записывает в Child значение *Node
62 Возвращает Child
```

<a id="sym-137389"></a>

## FDisasterRecoverySessionTreeNode::FindChild::__anon086426390202

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 58 · function

```
FDisasterRecoverySessionTreeNode::FindChild::__anon086426390202(const TSharedPtr<FDisasterRecoverySessionTreeNode>& MatchCandidate)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [&DesiredChild]
58 Возвращает DesiredChild.RepositoryId == MatchCandidate->GetSession()->RepositoryId
```

<a id="sym-137390"></a>

## FDisasterRecoverySessionTreeNode::IsLockedByAnotherProcess

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 65 · function

```
bool FDisasterRecoverySessionTreeNode::IsLockedByAnotherProcess() const
```

AST · строки 65–68

```
67 Возвращает Session ? Session->MountedByProcessId != 0 && Session->MountedByProcessId != FPlatformProcess::GetCurrentProcessId() : false
```

<a id="sym-137391"></a>

## SDisasterRecoverySessionTreeNodeWidget::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 85 · function

```
SDisasterRecoverySessionTreeNodeWidget::SLATE_BEGIN_ARGS(SDisasterRecoverySessionTreeNodeWidget)
```

AST · строки 85–88

```
86 Инициализирует — : _Font(FAppStyle::Get().GetFontStyle(TEXT("NormalFont")))
87 Пустое тело функции.
```

<a id="sym-137392"></a>

## SDisasterRecoverySessionTreeNodeWidget::Construct

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 94 · function

```
void SDisasterRecoverySessionTreeNodeWidget::Construct(const FArguments & InArgs,TSharedPtr<FDisasterRecoverySessionTreeNode> InTreeNode,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 94–155

```
96 Записывает в TreeNode значение MoveTemp(InTreeNode)
98 Объявляет — TSharedPtr<SWidget> NodeWidget;
99 Если (TreeNode->IsSessionNode())
101   Объявляет — FText DisplayedSessionName;
102   Объявляет — FString ProjectName;
103   Объявляет — FDateTime DateTime;
104   Если (!RecoveryService::TokenizeSessionName(TreeNode->GetSession()->SessionName, nullptr, nullptr, &ProjectName, &DateTime))
107     Записывает в DisplayedSessionName значение FText::AsCultureInvariant(TreeNode->GetSession()->SessionName)
109   Иначе
109     Если (TreeNode->GetSession()->IsImported())
112       Записывает в DisplayedSessionName значение FText::Format(LOCTEXT("DisplayedSessionName", "{0} {1}"), FText::AsCultureInvariant(ProjectName), FText::AsDateTime(DateTime))
114     Иначе
117       Записывает в DisplayedSessionName значение FText::AsDateTime(DateTime)
120   Объявляет — FSlateColor TextColor = TreeNode->GetSession()->IsUnreviewedCrash() ? FLinearColor(0.5f, 0.0f, 0.0f) : FSlateColor::UseForeground();
122   Записывает в NodeWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::AsCultureInvariant(DisplayedSessionName)) .ColorAndOpacity(TextColor) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(5, 0, 0, 0) [ SNew(STextBlock) .Text(this, &SDisasterRecoverySessionTreeNodeWidget::GetLockedByProcessText) .Visibility(this, &SDisasterRecoverySessionTreeNodeWidget::GetLockedByProcessVisibility) .ColorAndOpacity(TextColor) ]
141 Иначе
143   Записывает в NodeWidget значение SNew(STextBlock) .Text(TreeNode->GetCategoryName()) .Font(InArgs._Font)
148 Вызывает STableRow<TSharedPtr<FDisasterRecoverySessionTreeNode>>::Construct( STableRow<TSharedPtr<FDisasterRecoverySessionTreeNode>>::FArguments() .Content() [ NodeWidget.ToSharedRef() ], InOwnerTableView)
```

<a id="sym-137393"></a>

## SDisasterRecoverySessionTreeNodeWidget::GetLockedByProcessText

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 157 · function

```
FText SDisasterRecoverySessionTreeNodeWidget::GetLockedByProcessText() const
```

AST · строки 157–160

```
159 Возвращает FText::Format(LOCTEXT("LockedByProcess", "(Locked by process {0})"), TreeNode->GetSession()->MountedByProcessId)
```

<a id="sym-137394"></a>

## SDisasterRecoverySessionTreeNodeWidget::GetLockedByProcessVisibility

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 162 · function

```
EVisibility SDisasterRecoverySessionTreeNodeWidget::GetLockedByProcessVisibility() const
```

AST · строки 162–169

```
164 Если (TreeNode->IsLockedByAnotherProcess())
166   Возвращает EVisibility::Visible
168 Возвращает EVisibility::Collapsed
```

<a id="sym-137395"></a>

## SDisasterRecoveryHub::Construct

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 176 · function

```
void SDisasterRecoveryHub::Construct(const FArguments & InArgs,const TSharedPtr<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow,TSharedPtr<FDisasterRecoverySessionManager> InSessionManager)
```

AST · строки 176–299

```
178 Записывает в SessionManager значение MoveTemp(InSessionManager)
179 Записывает в OwnerTab значение ConstructUnderMajorTab
180 Записывает в OwnerWindow значение ConstructUnderWindow
181 Записывает в NextRefreshTime значение FDateTime::UtcNow() + FTimespan(0, 0, 2)
183 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FSlateColor(FLinearColor(0.6f, 0.6f, 0.6f))) .Padding(0) [ SNew(SVerticalBox) // Provide a 'context' to the user why this UI is shown. +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0, 6) [ SNew(STextBlock) .Text(InArgs._IntroductionText) .Visibility(InArgs._IntroductionText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible) ] // The toolbar containing the buttons. +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(2.0f, 2.0f)) [ MakeToolbarWidget() ] ] +SVerticalBox::Slot() [ SNew(SSplitter) .Orientation(EOrientation::Orient_Horizontal) +SSplitter::Slot() // Display the session lists. .Value(0.25) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(2.0f, 2.0f)) [ MakeSessionTreeView() ] ] +SSplitter::Slot() // Session activities [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) +SSplitter::Slot() // Session activities. [ MakeSessionActivityView() ] ] ] // RecoveryAll/Cancel buttons +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(0, 6) [ SNew(SUniformGridPanel) .SlotPadding(FMargin(2.0f, 0.0f)) .Visibility(InArgs._IsRecoveryMode ? EVisibility::Visible : EVisibility::Collapsed) +SUniformGridPanel::Slot(0, 0) [ SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Refresh")) .ToolTipText(this, &SDisasterRecoveryHub::GetRecoverAllButtonTooltip) .OnClicked(this, &SDisasterRecoveryHub::OnRecoverAllButtonClicked) .IsEnabled(this, &SDisasterRecoveryHub::IsRecoverAllButtonEnabled) .Text(LOCTEXT("RecoverAll", "Recover All")) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SNegativeActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Delete")) .ToolTipText(LOCTEXT("CancelRecoveryTooltip", "Discard any recoverable data for your assets and continue with their last saved state")) .OnClicked(this, &SDisasterRecoveryHub::OnCancelButtonClicked) .Text(LOCTEXT("Discard", "Discard")) ] ] ] ]
276 Записывает в UnreviewedCrashCategoryRootNode значение MakeShared<FDisasterRecoverySessionTreeNode>(LOCTEXT("UnreviewedCrashCategory", "Unreviewed Crashes"))
277 Записывает в LiveCategoryRootNode значение MakeShared<FDisasterRecoverySessionTreeNode>(LOCTEXT("LiveSessionsCategory", "Live Sessions"))
278 Записывает в RecentCategoryRootNode значение MakeShared<FDisasterRecoverySessionTreeNode>(LOCTEXT("RecentSessionsCategory", "Recents Sessions"))
279 Записывает в ImportedCategoryRootNode значение MakeShared<FDisasterRecoverySessionTreeNode>(LOCTEXT("ImportedSessionCategory", "Imported Sessions"))
282 Перебор — for (TSharedRef<FDisasterRecoverySession> Session : SessionManager->GetSessions())
284   Вызывает OnSessionAdded(MoveTemp(Session))
288 Вызывает SessionManager->OnSessionAdded().AddSP(this, &SDisasterRecoveryHub::OnSessionAdded)
289 Вызывает SessionManager->OnSessionUpdated().AddSP(this, &SDisasterRecoveryHub::OnSessionUpdated)
290 Вызывает SessionManager->OnSessionRemoved().AddSP(this, &SDisasterRecoveryHub::OnSessionRemoved)
293 Если (InArgs._IsRecoveryMode && UnreviewedCrashCategoryRootNode->GetChildren().Num())
295   Вызывает SessionTreeView->SetSelection(UnreviewedCrashCategoryRootNode->GetChildren()[0])
298 Вызывает SessionTreeView->RequestTreeRefresh()
```

<a id="sym-137396"></a>

## SDisasterRecoveryHub::MakeToolbarWidget

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 301 · function

```
TSharedRef<SWidget> SDisasterRecoveryHub::MakeToolbarWidget()
```

AST · строки 301–360

```
303 Объявляет — FName IconFontStyleName(TEXT("FontAwesome.16"));
305 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() // Import button .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .OnClicked(this, &SDisasterRecoveryHub::OnImportClicked) .ToolTipText(LOCTEXT("ImportTooltip", "Import a crashed session for inspection.")) .ContentPadding(FMargin(6, 4)) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle(IconFontStyleName)) .Text(FEditorFontGlyphs::Download) ] ] +SHorizontalBox::Slot() // Delete button .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .OnClicked(this, &SDisasterRecoveryHub::OnDeleteClicked) .IsEnabled(this, &SDisasterRecoveryHub::IsDeleteButtonEnabled) .ToolTipText(LOCTEXT("DeleteTooltip", "Delete the selected session.")) .ContentPadding(FMargin(6, 4)) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle(IconFontStyleName)) .Text(FEditorFontGlyphs::Trash) ] ] +SHorizontalBox::Slot() // Fill up the space. .FillWidth(1.0) [ SNew(SSpacer) ] +SHorizontalBox::Slot() // Config button .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .OnClicked(this, &SDisasterRecoveryHub::OnConfigClicked) .ToolTipText(LOCTEXT("ConfigureTooltip", "Open the configuration tab.")) .ContentPadding(FMargin(6, 4)) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle(IconFontStyleName)) .Text(FEditorFontGlyphs::Cogs) ] ]
```

<a id="sym-137397"></a>

## SDisasterRecoveryHub::OnImportClicked

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 362 · function

```
FReply SDisasterRecoveryHub::OnImportClicked()
```

AST · строки 362–400

```
364 Объявляет — static const FString SessionInfoFilename = TEXT("SessionInfo.json");
366 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
367 Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
368 Объявляет — FString FileTypes = "SessionInfo.json|*.json";
369 Объявляет — TArray<FString> OpenFilenames;
370 Объявляет — int32 FilterIndex;
372 Объявляет — bool bOpened = DesktopPlatform->OpenFileDialog( ParentWindowWindowHandle, LOCTEXT("ImportDialogTitle", "Import a Session").ToString(), FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_IMPORT), // Default path. SessionInfoFilename, // Default file FileTypes, // Filter EFileDialogFlags::None, OpenFilenames, FilterIndex);
382 Если (bOpened)
384   Объявляет — TVariant<TSharedPtr<FDisasterRecoverySession>, FText> ImportResult = SessionManager->ImportSession(OpenFilenames[0]);
385   Если (ImportResult.IsType<TSharedPtr<FDisasterRecoverySession>>())
388     Если (TSharedPtr<FDisasterRecoverySessionTreeNode> Node = ImportedCategoryRootNode->FindChild(*ImportResult.Get<TSharedPtr<FDisasterRecoverySession>>()))
390       Вызывает SessionTreeView->SetSelection(Node)
393   Иначе
395     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("FailedToImportMsg", "Failed to import the session. {0}"), ImportResult.Get<FText>()), LOCTEXT("FailedToImportTitle", "Import Failed"))
399 Возвращает FReply::Handled()
```

<a id="sym-137398"></a>

## SDisasterRecoveryHub::OnDeleteClicked

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 402 · function

```
FReply SDisasterRecoveryHub::OnDeleteClicked()
```

AST · строки 402–409

```
404 Если (SelectedSessionNode && SelectedSessionNode->IsSessionNode() && !SelectedSessionNode->GetSession()->IsLive())
406   Вызывает SessionManager->DiscardSession(*SelectedSessionNode->GetSession())
408 Возвращает FReply::Handled()
```

<a id="sym-137399"></a>

## SDisasterRecoveryHub::IsDeleteButtonEnabled

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 411 · function

```
bool SDisasterRecoveryHub::IsDeleteButtonEnabled() const
```

AST · строки 411–414

```
413 Возвращает SelectedSessionNode && SelectedSessionNode->IsSessionNode() && !SelectedSessionNode->GetSession()->IsLive() && !SelectedSessionNode->IsLockedByAnotherProcess()
```

<a id="sym-137400"></a>

## SDisasterRecoveryHub::OnConfigClicked

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 416 · function

```
FReply SDisasterRecoveryHub::OnConfigClicked()
```

AST · строки 416–420

```
418 Вызывает FModuleManager::GetModulePtr<ISettingsModule>("Settings")->ShowViewer(DisasterRecoveryUtil::GetSettingsContainerName(), DisasterRecoveryUtil::GetSettingsCategoryName(), DisasterRecoveryUtil::GetSettingsSectionName())
419 Возвращает FReply::Handled()
```

<a id="sym-137401"></a>

## SDisasterRecoveryHub::MakeSessionTreeView

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 422 · function

```
TSharedRef<SWidget> SDisasterRecoveryHub::MakeSessionTreeView()
```

AST · строки 422–434

```
424 Возвращает SAssignNew(SessionTreeView, STreeView<TSharedPtr<FDisasterRecoverySessionTreeNode>>) .TreeItemsSource(&SessionTreeRootNodes) .OnGenerateRow(this, &SDisasterRecoveryHub::OnGenerateSessionTreeNodeWidget) .OnGetChildren(this, &SDisasterRecoveryHub::OnGetSessionTreeNodeChildren) .OnSelectionChanged(this, &SDisasterRecoveryHub::OnSessionSelectionChanged) .OnSetExpansionRecursive(this, &SDisasterRecoveryHub::OnSetSessionTreeExpansionRecursive) .SelectionMode(ESelectionMode::Single) .HeaderRow(SNew(SHeaderRow) +SHeaderRow::Column(DisasterRecoveryUtil::SessionColId) .DefaultLabel(LOCTEXT("SessionColumnHeader", "Sessions")))
```

<a id="sym-137402"></a>

## SDisasterRecoveryHub::OnGenerateSessionTreeNodeWidget

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 436 · function

```
TSharedRef<ITableRow> SDisasterRecoveryHub::OnGenerateSessionTreeNodeWidget(TSharedPtr<FDisasterRecoverySessionTreeNode> TreeNode,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 436–440

```
438 Возвращает SNew(SDisasterRecoverySessionTreeNodeWidget, TreeNode, OwnerTable) .Font(TreeNode == UnreviewedCrashCategoryRootNode ? FAppStyle::Get().GetFontStyle(TEXT("BoldFont")) : FAppStyle::Get().GetFontStyle( TEXT("NormalFont")))
```

<a id="sym-137403"></a>

## SDisasterRecoveryHub::OnGetSessionTreeNodeChildren

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 442 · function

```
void SDisasterRecoveryHub::OnGetSessionTreeNodeChildren(TSharedPtr<FDisasterRecoverySessionTreeNode> InParent,TArray<TSharedPtr<FDisasterRecoverySessionTreeNode>> & OutChildren) const
```

AST · строки 442–451

```
444 Если (InParent->IsCategoryNode())
446   Перебор — for (TSharedPtr<FDisasterRecoverySessionTreeNode> Child : InParent->GetChildren())
448     Вызывает OutChildren.Add(MoveTemp(Child))
```

<a id="sym-137404"></a>

## SDisasterRecoveryHub::OnSetSessionTreeExpansionRecursive

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 453 · function

```
void SDisasterRecoveryHub::OnSetSessionTreeExpansionRecursive(TSharedPtr<FDisasterRecoverySessionTreeNode> InTreeNode,bool bInIsItemExpanded)
```

AST · строки 453–459

```
455 Если (InTreeNode.IsValid())
457   Вызывает SessionTreeView->SetItemExpansion(InTreeNode, bInIsItemExpanded)
```

<a id="sym-137405"></a>

## SDisasterRecoveryHub::OnSessionAdded

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 461 · function

```
void SDisasterRecoveryHub::OnSessionAdded(TSharedRef<FDisasterRecoverySession> InAddedSession)
```

AST · строки 461–494

```
464 Объявляет — auto AddSessionNodeFn = [this](TSharedRef<FDisasterRecoverySession> Session, TSharedPtr<FDisasterRecoverySessionTreeNode> CategoryNode, int32 CategoryNodeInsertPosition) { CategoryNode->AddChild(MakeShared<FDisasterRecoverySessionTreeNode>(MoveTemp(Session))); if (CategoryNode->GetChildren().Num() == 1) // Should the category node added to the tree? { SessionTreeRootNodes.Insert(CategoryNode, CategoryNodeInsertPosition); OnSetSessionTreeExpansionRecursive(CategoryNode, /*bInIsItemExpanded*/true); } };
475 Если (InAddedSession->IsRecent())
477   Вызывает AddSessionNodeFn(MoveTemp(InAddedSession), RecentCategoryRootNode, ImportedCategoryRootNode->GetChildren().Num() == 0 ? SessionTreeRootNodes.Num() : SessionTreeRootNodes.Num() - 1)
479 Иначе
479   Если (InAddedSession->IsImported())
481     Вызывает AddSessionNodeFn(MoveTemp(InAddedSession), ImportedCategoryRootNode, SessionTreeRootNodes.Num())
483   Иначе
483     Если (InAddedSession->IsUnreviewedCrash())
485       Вызывает AddSessionNodeFn(MoveTemp(InAddedSession), UnreviewedCrashCategoryRootNode, 0)
487     Иначе
489       Вызывает check(InAddedSession->IsLive())
490       Вызывает AddSessionNodeFn(MoveTemp(InAddedSession), LiveCategoryRootNode, UnreviewedCrashCategoryRootNode->GetChildren().Num() ? 1 : 0)
493 Вызывает SessionTreeView->RequestTreeRefresh()
```

<a id="sym-137406"></a>

## SDisasterRecoveryHub::OnSessionAdded::__anon086426390302

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 465 · function

```
SDisasterRecoveryHub::OnSessionAdded::__anon086426390302(TSharedRef<FDisasterRecoverySession> Session, TSharedPtr<FDisasterRecoverySessionTreeNode> CategoryNode, int32 CategoryNodeInsertPosition)
```

Лямбда AST · строки 465–472

```
464 Захват лямбды — [this]
466 Вызывает CategoryNode->AddChild(MakeShared<FDisasterRecoverySessionTreeNode>(MoveTemp(Session)))
467 Если (CategoryNode->GetChildren().Num() == 1)
469   Вызывает SessionTreeRootNodes.Insert(CategoryNode, CategoryNodeInsertPosition)
470   Вызывает OnSetSessionTreeExpansionRecursive(CategoryNode, /*bInIsItemExpanded*/true)
```

<a id="sym-137407"></a>

## SDisasterRecoveryHub::OnSessionUpdated

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 496 · function

```
void SDisasterRecoveryHub::OnSessionUpdated(TSharedRef<FDisasterRecoverySession> InUpdatedSession)
```

AST · строки 496–517

```
498 Если (const TSharedPtr<FDisasterRecoverySessionTreeNode>* UnreviewedCrash = UnreviewedCrashCategoryRootNode->GetChildren().FindByPredicate([InUpdatedSession](const TSharedPtr<FDisasterRecoverySessionTreeNode>& MatchCandidate) { return MatchCandidate->GetSession()->RepositoryId == InUpdatedSession->RepositoryId; }))
500   Если (InUpdatedSession->IsRecent())
502     Объявляет — TSharedPtr<FDisasterRecoverySessionTreeNode> ToMove = *UnreviewedCrash;
503     Вызывает OnSessionRemoved(InUpdatedSession->RepositoryId)
504     Вызывает OnSessionAdded(InUpdatedSession)
507 Иначе
507   Если (const TSharedPtr<FDisasterRecoverySessionTreeNode>* Live = LiveCategoryRootNode->GetChildren().FindByPredicate([InUpdatedSession](const TSharedPtr<FDisasterRecoverySessionTreeNode>& MatchCandidate) { return MatchCandidate->GetSession()->RepositoryId == InUpdatedSession->RepositoryId; }))
509     Если (InUpdatedSession->IsRecent())
511       Объявляет — TSharedPtr<FDisasterRecoverySessionTreeNode> ToMove = *Live;
512       Вызывает OnSessionRemoved(InUpdatedSession->RepositoryId)
513       Вызывает OnSessionAdded(InUpdatedSession)
```

<a id="sym-137408"></a>

## SDisasterRecoveryHub::OnSessionUpdated::__anon086426390402

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 498 · function

```
SDisasterRecoveryHub::OnSessionUpdated::__anon086426390402(const TSharedPtr<FDisasterRecoverySessionTreeNode>& MatchCandidate)
```

Лямбда AST · строки 498–498

```
498 Захват лямбды — [InUpdatedSession]
498 Возвращает MatchCandidate->GetSession()->RepositoryId == InUpdatedSession->RepositoryId
```

<a id="sym-137409"></a>

## SDisasterRecoveryHub::OnSessionUpdated::__anon086426390502

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 507 · function

```
SDisasterRecoveryHub::OnSessionUpdated::__anon086426390502(const TSharedPtr<FDisasterRecoverySessionTreeNode>& MatchCandidate)
```

Лямбда AST · строки 507–507

```
507 Захват лямбды — [InUpdatedSession]
507 Возвращает MatchCandidate->GetSession()->RepositoryId == InUpdatedSession->RepositoryId
```

<a id="sym-137410"></a>

## SDisasterRecoveryHub::OnSessionRemoved

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 519 · function

```
void SDisasterRecoveryHub::OnSessionRemoved(const FGuid & RemovedSessionRepositoryId)
```

AST · строки 519–542

```
521 Объявляет — auto RemoveNodeFn = [this](TSharedPtr<FDisasterRecoverySessionTreeNode>& CategoryNode, const FGuid& SessionRepositoryId) { if (CategoryNode->RemoveChild(SessionRepositoryId)) { if (CategoryNode->GetChildren().Num() == 0) { SessionTreeRootNodes.Remove(CategoryNode); // Don't keep empty root node in the tree view. } return true; } return false; };
535 Если (RemoveNodeFn(UnreviewedCrashCategoryRootNode, RemovedSessionRepositoryId) || RemoveNodeFn(LiveCategoryRootNode, RemovedSessionRepositoryId) || RemoveNodeFn(RecentCategoryRootNode, RemovedSessionRepositoryId) || RemoveNodeFn(ImportedCategoryRootNode, RemovedSessionRepositoryId))
540   Вызывает SessionTreeView->RequestTreeRefresh()
```

<a id="sym-137411"></a>

## SDisasterRecoveryHub::OnSessionRemoved::__anon086426390602

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 522 · function

```
SDisasterRecoveryHub::OnSessionRemoved::__anon086426390602(TSharedPtr<FDisasterRecoverySessionTreeNode>& CategoryNode, const FGuid& SessionRepositoryId)
```

Лямбда AST · строки 522–532

```
521 Захват лямбды — [this]
523 Если (CategoryNode->RemoveChild(SessionRepositoryId))
525   Если (CategoryNode->GetChildren().Num() == 0)
527     Вызывает SessionTreeRootNodes.Remove(CategoryNode)
529   Возвращает true
531 Возвращает false
```

<a id="sym-137412"></a>

## SDisasterRecoveryHub::OnSessionSelectionChanged

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 544 · function

```
void SDisasterRecoveryHub::OnSessionSelectionChanged(TSharedPtr<FDisasterRecoverySessionTreeNode> InSelectedNode,ESelectInfo::Type SelectInfo)
```

AST · строки 544–576

```
546 Записывает в SelectedSessionNode значение InSelectedNode
547 Вызывает SelectedSessionActivityStream.Reset()
548 Вызывает ActivityView->Reset()
549 Записывает в LoadingSessionErrorMsg значение FText::GetEmpty()
551 Если (!InSelectedNode)
553   Завершает вызов без значения
555 Иначе
555   Если (TSharedPtr<FDisasterRecoverySession> RecoverySession = SelectedSessionNode->GetSession())
557     Записывает в bLoadingActivities значение true
558     Объявляет — TWeakPtr<FDisasterRecoverySessionTreeNode> WeakSelectedSession = SelectedSessionNode;
559     Вызывает SessionManager->LoadSession(RecoverySession.ToSharedRef()).Next([this, WeakSelectedSession](TVariant<TSharedPtr<FConcertActivityStream>, FText> Result) { TSharedPtr<FDisasterRecoverySessionTreeNode> SelectedNode = WeakSelectedSession.Pin(); if (SelectedNode != nullptr && SelectedNode == SelectedSessionNode) // Selected session did not change since the time the call was made. { if (Result.IsType<TSharedPtr<FConcertActivityStream>>()) // Activity stream was created and user can scroll it. { SelectedSessionActivityStream = Result.Get<TSharedPtr<FConcertActivityStream>>(); } else // The function failed. { bLoadingActivities = false; LoadingSessionErrorMsg = Result.Get<FText>(); } } })
```

<a id="sym-137413"></a>

## SDisasterRecoveryHub::OnSessionSelectionChanged::__anon086426390702

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 560 · function

```
SDisasterRecoveryHub::OnSessionSelectionChanged::__anon086426390702(TVariant<TSharedPtr<FConcertActivityStream>, FText> Result)
```

Лямбда AST · строки 560–574

```
559 Захват лямбды — [this, WeakSelectedSession]
561 Объявляет — TSharedPtr<FDisasterRecoverySessionTreeNode> SelectedNode = WeakSelectedSession.Pin();
562 Если (SelectedNode != nullptr && SelectedNode == SelectedSessionNode)
564   Если (Result.IsType<TSharedPtr<FConcertActivityStream>>())
566     Записывает в SelectedSessionActivityStream значение Result.Get<TSharedPtr<FConcertActivityStream>>()
568   Иначе
570     Записывает в bLoadingActivities значение false
571     Записывает в LoadingSessionErrorMsg значение Result.Get<FText>()
```

<a id="sym-137414"></a>

## SDisasterRecoveryHub::MakeSessionActivityView

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 578 · function

```
TSharedRef<SWidget> SDisasterRecoveryHub::MakeSessionActivityView()
```

AST · строки 578–597

```
580 Возвращает SAssignNew(ActivityView, SConcertSessionRecovery) .OnFetchActivities(this, &SDisasterRecoveryHub::FetchActivities) .WithClientAvatarColorColumn(false) // Disaster recovery has only one user, the local one. .WithClientNameColumn(false) .WithOperationColumn(true) .WithPackageColumn(true) .DetailsAreaVisibility(ShouldDisplayActivityDetails() ? EVisibility::Visible : EVisibility::Collapsed) .IsConnectionActivityFilteringEnabled(false) // Not valuable and ignored by Disaster Recovery (DR). DR sessions are for the local user only and join/leave are not recoverable but this will also ignore when the local user joins/leaves a Multi-User session. .IsLockActivityFilteringEnabled(false) // Not valuable and ignored by Disaster Recovery (DR). DR sessions are for the local user only but lock/unlock are not recoverable but this will also ignore when the local user locks/unlocks assets in a Multi-User session. .IsPackageActivityFilteringEnabled(true) // Enabled and displayed by default. .IsTransactionActivityFilteringEnabled(true) // Enabled and displayed by default. .IsReplicationActivityFilteringEnabled(true) // Enabled and displayed by default. .IsIgnoredActivityFilteringEnabled(true) // Events ignored when restoring are not displayed by default. Enabled to inspect Multi-User transaction/package activities recorded (but not recoverable) by disaster recovery session in case the crash occurred during the Multi-User session. .AreRecoverAllAndCancelButtonsVisible(false) // Replaced by this widget own (for better placement) .IsRecoverThroughButtonsVisible(this, &SDisasterRecoveryHub::IsRecoverThroughButtonVisible) .OnRestore([this](TSharedPtr<FConcertSessionActivity> ThroughActivity) { OnRecoverThroughButtonClicked(ThroughActivity); return /*DismissWindow*/false; }) // Invoked when the 'Recover Through' button is clicked. .NoActivitiesReasonText(this, &SDisasterRecoveryHub::GetNoActivityDisplayedReason)
```

<a id="sym-137415"></a>

## SDisasterRecoveryHub::MakeSessionActivityView::__anon086426390802

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 595 · function

```
SDisasterRecoveryHub::MakeSessionActivityView::__anon086426390802(TSharedPtr<FConcertSessionActivity> ThroughActivity)
```

Лямбда AST · строки 595–595

```
595 Захват лямбды — [this]
595 Вызывает OnRecoverThroughButtonClicked(ThroughActivity)
595 Возвращает /*DismissWindow*/false
```

<a id="sym-137416"></a>

## SDisasterRecoveryHub::GetNoActivityDisplayedReason

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 599 · function

```
FText SDisasterRecoveryHub::GetNoActivityDisplayedReason() const
```

AST · строки 599–621

```
601 Если (ActivityView->GetTotalActivityNum() > 0)
603   Возвращает FText::GetEmpty()
605 Иначе
605   Если (!SelectedSessionNode)
607     Возвращает LOCTEXT("NoSessionSelected", "No session selected")
609   Иначе
609     Если (bLoadingActivities)
611       Возвращает LOCTEXT("LoadingActivities", "Loading Activities...")
613     Иначе
613       Если (!LoadingSessionErrorMsg.IsEmpty())
615         Возвращает LoadingSessionErrorMsg
617       Иначе
619         Возвращает LOCTEXT("NoSessionActivities", "The selected session doesn't have any activities")
```

<a id="sym-137417"></a>

## SDisasterRecoveryHub::FetchActivities

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 623 · function

```
bool SDisasterRecoveryHub::FetchActivities(TArray<TSharedPtr<FConcertSessionActivity>> & InOutActivities,int32 & OutFetchedCount,FText & ErrorMsg)
```

AST · строки 623–633

```
625 Если (SelectedSessionActivityStream)
627   Объявляет — bool bEndOfStream = SelectedSessionActivityStream->Read(InOutActivities, OutFetchedCount, ErrorMsg);
628   Записывает в bLoadingActivities значение !bEndOfStream
629   Возвращает bEndOfStream
632 Возвращает false
```

<a id="sym-137418"></a>

## SDisasterRecoveryHub::IsRecoverAllButtonEnabled

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 635 · function

```
bool SDisasterRecoveryHub::IsRecoverAllButtonEnabled() const
```

AST · строки 635–646

```
637 Если (!SelectedSessionNode)
639   Возвращает false
641 Иначе
641   Если (TSharedPtr<FDisasterRecoverySession> Session = SelectedSessionNode->GetSession())
643     Возвращает (Session->IsUnreviewedCrash()) && Session->MountedByProcessId == FPlatformProcess::GetCurrentProcessId()
645 Возвращает false
```

<a id="sym-137419"></a>

## SDisasterRecoveryHub::GetRecoverAllButtonTooltip

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 648 · function

```
FText SDisasterRecoveryHub::GetRecoverAllButtonTooltip() const
```

Возвращает результат ActivityView->GetRecoverAllButtonTooltip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–651

```
650 Возвращает ActivityView->GetRecoverAllButtonTooltip()
```

<a id="sym-137420"></a>

## SDisasterRecoveryHub::OnRecoverAllButtonClicked

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 653 · function

```
FReply SDisasterRecoveryHub::OnRecoverAllButtonClicked()
```

AST · строки 653–656

```
655 Возвращает RecoverThrough(ActivityView->GetMostRecentActivity())
```

<a id="sym-137421"></a>

## SDisasterRecoveryHub::IsRecoverThroughButtonVisible

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 658 · function

```
bool SDisasterRecoveryHub::IsRecoverThroughButtonVisible() const
```

Возвращает результат IsRecoverAllButtonEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–661

```
660 Возвращает IsRecoverAllButtonEnabled()
```

<a id="sym-137422"></a>

## SDisasterRecoveryHub::OnRecoverThroughButtonClicked

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 663 · function

```
void SDisasterRecoveryHub::OnRecoverThroughButtonClicked(TSharedPtr<FConcertSessionActivity> ThroughActivity)
```

Передаёт управление RecoverThrough с аргументами ThroughActivity. Сам вызов записан как отдельная инструкция.

AST · строки 663–666

```
665 Вызывает RecoverThrough(ThroughActivity)
```

<a id="sym-137423"></a>

## SDisasterRecoveryHub::RecoverThrough

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 668 · function

```
FReply SDisasterRecoveryHub::RecoverThrough(TSharedPtr<FConcertSessionActivity> ThroughActivity)
```

AST · строки 668–677

```
670 Если (SelectedSessionNode && !SelectedSessionNode->IsCategoryNode() && ThroughActivity)
672   Вызывает SessionManager->LeaveSession()
673   Вызывает SessionManager->RestoreAndJoinSession(SelectedSessionNode->GetSession(), ThroughActivity)
676 Возвращает DismissWidget()
```

<a id="sym-137424"></a>

## SDisasterRecoveryHub::OnCancelButtonClicked

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 679 · function

```
FReply SDisasterRecoveryHub::OnCancelButtonClicked()
```

Возвращает результат DismissWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–682

```
681 Возвращает DismissWidget()
```

<a id="sym-137425"></a>

## SDisasterRecoveryHub::DismissWidget

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 684 · function

```
FReply SDisasterRecoveryHub::DismissWidget()
```

AST · строки 684–695

```
686 Если (TSharedPtr<SDockTab> OwnerTabPin = OwnerTab.Pin())
688   Вызывает OwnerTabPin->RequestCloseTab()
690 Иначе
690   Если (TSharedPtr<SWindow> OwnerWindowPin = OwnerWindow.Pin())
692     Вызывает OwnerWindowPin->RequestDestroyWindow()
694 Возвращает FReply::Handled()
```

<a id="sym-137426"></a>

## SDisasterRecoveryHub::Tick

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.cpp, строка 697 · function

```
void SDisasterRecoveryHub::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 697–704

```
699 Если (NextRefreshTime < FDateTime::UtcNow())
701   Вызывает SessionManager->Refresh()
702   Записывает в NextRefreshTime значение FDateTime::UtcNow() + FTimespan(0, 0, 2)
```

<a id="sym-137427"></a>

## SDisasterRecoveryHub::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 27 · function

```
SDisasterRecoveryHub::SLATE_BEGIN_ARGS(SDisasterRecoveryHub)
```

AST · строки 27–30

```
28 Инициализирует — : _IsRecoveryMode(false)
29 Пустое тело функции.
```

<a id="sym-137428"></a>

## SDisasterRecoveryHub::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 32 · prototype

```
SDisasterRecoveryHub::SLATE_ARGUMENT(FText,IntroductionText)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
A short text explaining why this UI is presented to the user.
```

<a id="sym-137429"></a>

## SDisasterRecoveryHub::Construct

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 46 · prototype

```
void SDisasterRecoveryHub::Construct(const FArguments & InArgs,const TSharedPtr<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow,TSharedPtr<FDisasterRecoverySessionManager> InSessionManager)
```

[Разбор связанной реализации](symbols-0138.md#sym-137395)

Комментарий исходника

```
Constructs the recovery hup.

@param InArgs The Slate argument list.
@param ConstructUnderMajorTab The major tab which will contain the session front-end.
@param ConstructUnderWindow The window in which this widget is being constructed.
@param InSyncClient The sync client.
```

<a id="sym-137430"></a>

## SDisasterRecoveryHub::Tick

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 48 · prototype

```
void SDisasterRecoveryHub::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0138.md#sym-137426)

<a id="sym-137431"></a>

## SDisasterRecoveryHub::MakeToolbarWidget

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 52 · prototype

```
TSharedRef<SWidget> SDisasterRecoveryHub::MakeToolbarWidget()
```

[Разбор связанной реализации](symbols-0138.md#sym-137396)

Комментарий исходника

```
Toolbar buttons.
```

<a id="sym-137432"></a>

## SDisasterRecoveryHub::IsDeleteButtonEnabled

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 53 · prototype

```
bool SDisasterRecoveryHub::IsDeleteButtonEnabled() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137399)

<a id="sym-137433"></a>

## SDisasterRecoveryHub::OnDeleteClicked

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 54 · prototype

```
FReply SDisasterRecoveryHub::OnDeleteClicked()
```

[Разбор связанной реализации](symbols-0138.md#sym-137398)

<a id="sym-137434"></a>

## SDisasterRecoveryHub::OnConfigClicked

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 55 · prototype

```
FReply SDisasterRecoveryHub::OnConfigClicked()
```

[Разбор связанной реализации](symbols-0138.md#sym-137400)

<a id="sym-137435"></a>

## SDisasterRecoveryHub::OnImportClicked

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 56 · prototype

```
FReply SDisasterRecoveryHub::OnImportClicked()
```

[Разбор связанной реализации](symbols-0138.md#sym-137397)

<a id="sym-137436"></a>

## SDisasterRecoveryHub::MakeSessionTreeView

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 59 · prototype

```
TSharedRef<SWidget> SDisasterRecoveryHub::MakeSessionTreeView()
```

[Разбор связанной реализации](symbols-0138.md#sym-137401)

Комментарий исходника

```
Sessions tree view.
```

<a id="sym-137437"></a>

## SDisasterRecoveryHub::OnSessionAdded

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 60 · prototype

```
void SDisasterRecoveryHub::OnSessionAdded(TSharedRef<FDisasterRecoverySession> InAddedSession)
```

[Разбор связанной реализации](symbols-0138.md#sym-137405)

<a id="sym-137438"></a>

## SDisasterRecoveryHub::OnSessionUpdated

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 61 · prototype

```
void SDisasterRecoveryHub::OnSessionUpdated(TSharedRef<FDisasterRecoverySession> InUpdatedSession)
```

[Разбор связанной реализации](symbols-0138.md#sym-137407)

<a id="sym-137439"></a>

## SDisasterRecoveryHub::OnSessionRemoved

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 62 · prototype

```
void SDisasterRecoveryHub::OnSessionRemoved(const FGuid & SessionRepositoryId)
```

[Разбор связанной реализации](symbols-0138.md#sym-137410)

<a id="sym-137440"></a>

## SDisasterRecoveryHub::OnSessionSelectionChanged

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 63 · prototype

```
void SDisasterRecoveryHub::OnSessionSelectionChanged(TSharedPtr<FDisasterRecoverySessionTreeNode> SelectedNode,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0138.md#sym-137412)

<a id="sym-137441"></a>

## SDisasterRecoveryHub::OnGenerateSessionTreeNodeWidget

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 64 · prototype

```
TSharedRef<ITableRow> SDisasterRecoveryHub::OnGenerateSessionTreeNodeWidget(TSharedPtr<FDisasterRecoverySessionTreeNode> TreeNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0138.md#sym-137402)

<a id="sym-137442"></a>

## SDisasterRecoveryHub::OnGetSessionTreeNodeChildren

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 65 · prototype

```
void SDisasterRecoveryHub::OnGetSessionTreeNodeChildren(TSharedPtr<FDisasterRecoverySessionTreeNode> InParent,TArray<TSharedPtr<FDisasterRecoverySessionTreeNode>> & OutChildren) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137403)

<a id="sym-137443"></a>

## SDisasterRecoveryHub::OnSetSessionTreeExpansionRecursive

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 66 · prototype

```
void SDisasterRecoveryHub::OnSetSessionTreeExpansionRecursive(TSharedPtr<FDisasterRecoverySessionTreeNode> InTreeNode,bool bInIsItemExpanded)
```

[Разбор связанной реализации](symbols-0138.md#sym-137404)

<a id="sym-137444"></a>

## SDisasterRecoveryHub::MakeSessionActivityView

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 69 · prototype

```
TSharedRef<SWidget> SDisasterRecoveryHub::MakeSessionActivityView()
```

[Разбор связанной реализации](symbols-0138.md#sym-137414)

Комментарий исходника

```
Selected session activities.
```

<a id="sym-137445"></a>

## SDisasterRecoveryHub::ShouldDisplayActivityDetails

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 70 · function

```
bool SDisasterRecoveryHub::ShouldDisplayActivityDetails() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-137446"></a>

## SDisasterRecoveryHub::FetchActivities

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 71 · prototype

```
bool SDisasterRecoveryHub::FetchActivities(TArray<TSharedPtr<FConcertSessionActivity>> & InOutActivities,int32 & OutFetchedCount,FText & ErrorMsg)
```

[Разбор связанной реализации](symbols-0138.md#sym-137417)

<a id="sym-137447"></a>

## SDisasterRecoveryHub::GetNoActivityDisplayedReason

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 72 · prototype

```
FText SDisasterRecoveryHub::GetNoActivityDisplayedReason() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137416)

<a id="sym-137448"></a>

## SDisasterRecoveryHub::GetRecoverAllButtonTooltip

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 75 · prototype

```
FText SDisasterRecoveryHub::GetRecoverAllButtonTooltip() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137419)

Комментарий исходника

```
Recover buttons.
```

<a id="sym-137449"></a>

## SDisasterRecoveryHub::OnRecoverAllButtonClicked

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 76 · prototype

```
FReply SDisasterRecoveryHub::OnRecoverAllButtonClicked()
```

[Разбор связанной реализации](symbols-0138.md#sym-137420)

<a id="sym-137450"></a>

## SDisasterRecoveryHub::OnRecoverThroughButtonClicked

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 77 · prototype

```
void SDisasterRecoveryHub::OnRecoverThroughButtonClicked(TSharedPtr<FConcertSessionActivity> ThroughActivity)
```

[Разбор связанной реализации](symbols-0138.md#sym-137422)

<a id="sym-137451"></a>

## SDisasterRecoveryHub::RecoverThrough

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 78 · prototype

```
FReply SDisasterRecoveryHub::RecoverThrough(TSharedPtr<FConcertSessionActivity> ThroughActivity)
```

[Разбор связанной реализации](symbols-0138.md#sym-137423)

<a id="sym-137452"></a>

## SDisasterRecoveryHub::IsRecoverAllButtonEnabled

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 79 · prototype

```
bool SDisasterRecoveryHub::IsRecoverAllButtonEnabled() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137418)

<a id="sym-137453"></a>

## SDisasterRecoveryHub::IsRecoverThroughButtonVisible

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 80 · prototype

```
bool SDisasterRecoveryHub::IsRecoverThroughButtonVisible() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137421)

<a id="sym-137454"></a>

## SDisasterRecoveryHub::OnCancelButtonClicked

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 83 · prototype

```
FReply SDisasterRecoveryHub::OnCancelButtonClicked()
```

[Разбор связанной реализации](symbols-0138.md#sym-137424)

Комментарий исходника

```
Cancel/Dismiss.
```

<a id="sym-137455"></a>

## SDisasterRecoveryHub::DismissWidget

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Private/SDisasterRecoveryHub.h, строка 84 · prototype

```
FReply SDisasterRecoveryHub::DismissWidget()
```

[Разбор связанной реализации](symbols-0138.md#sym-137425)

<a id="sym-137456"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Public/IDisasterRecoveryClientModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisasterRecovery,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-137457"></a>

## IDisasterRecoveryClientModule::Get

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Public/IDisasterRecoveryClientModule.h, строка 26 · function

```
IDisasterRecoveryClientModule & IDisasterRecoveryClientModule::Get()
```

Границы Ctags · строки 26–30

```
28 Объявляет — static const FName ModuleName = "DisasterRecoveryClient";
29 Возвращает FModuleManager::LoadModuleChecked<IDisasterRecoveryClientModule>(ModuleName)
```

<a id="sym-137458"></a>

## IDisasterRecoveryClientModule::IsAvailable

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Public/IDisasterRecoveryClientModule.h, строка 37 · function

```
bool IDisasterRecoveryClientModule::IsAvailable()
```

AST · строки 37–41

```
39 Объявляет — static const FName ModuleName = "DisasterRecoveryClient";
40 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-137459"></a>

## IDisasterRecoveryClientModule::GetClient

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/Public/IDisasterRecoveryClientModule.h, строка 47 · prototype

```
TSharedPtr<IConcertSyncClient> IDisasterRecoveryClientModule::GetClient() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-137460"></a>

## LLM_DEFINE_TAG

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 52 · prototype

```
LLM_DEFINE_TAG(Concert_ConcertWorkspaceUI)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-137461"></a>

## TWidgetTypeTraits::SupportsInvalidation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 65 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-137462"></a>

## SConcertWorkspaceLockStateIndicator::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 77 · function

```
SConcertWorkspaceLockStateIndicator::SLATE_BEGIN_ARGS(SConcertWorkspaceLockStateIndicator)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-137463"></a>

## SConcertWorkspaceLockStateIndicator::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 78 · prototype

```
SConcertWorkspaceLockStateIndicator::SLATE_ARGUMENT(FName,AssetPath)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-137464"></a>

## SConcertWorkspaceLockStateIndicator::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 85 · function

```
void SConcertWorkspaceLockStateIndicator::Construct(const FArguments & InArgs,TSharedPtr<FConcertWorkspaceUI> InWorkspaceFrontend)
```

AST · строки 85–107

```
87 Записывает в WorkspaceFrontend значение MoveTemp(InWorkspaceFrontend)
88 Записывает в AssetPath значение InArgs._AssetPath
89 Вызывает SetVisibility(MakeAttributeSP(this, &SConcertWorkspaceLockStateIndicator::GetVisibility))
91 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() // A colored plane (avatar color) that leaks through the lock image transparent parts (if any). [ SNew(SImage) .ColorAndOpacity(this, &SConcertWorkspaceLockStateIndicator::GetBackgroundColor) .Image(LockBackgroundBrush) ] +SOverlay::Slot() // The lock image on top. [ SNew(SImage) .Image(this, &SConcertWorkspaceLockStateIndicator::GetImageBrush) ] ]
```

<a id="sym-137465"></a>

## SConcertWorkspaceLockStateIndicator::CacheIndicatorBrushes

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 110 · function

```
void SConcertWorkspaceLockStateIndicator::CacheIndicatorBrushes()
```

AST · строки 110–118

```
112 Если (MyLockBrush == nullptr)
114   Записывает в LockBackgroundBrush значение FConcertFrontendStyle::Get()->GetBrush(TEXT("Concert.LockBackground"))
115   Записывает в MyLockBrush значение FConcertFrontendStyle::Get()->GetBrush(TEXT("Concert.MyLock"))
116   Записывает в OtherLockBrush значение FConcertFrontendStyle::Get()->GetBrush(TEXT("Concert.OtherLock"))
```

<a id="sym-137466"></a>

## SConcertWorkspaceLockStateIndicator::GetVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 121 · function

```
EVisibility SConcertWorkspaceLockStateIndicator::GetVisibility() const
```

AST · строки 121–125

```
124 Возвращает WorkspaceFrontend->GetResourceLockId(AssetPath).IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-137467"></a>

## SConcertWorkspaceLockStateIndicator::GetBackgroundColor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 127 · function

```
FSlateColor SConcertWorkspaceLockStateIndicator::GetBackgroundColor() const
```

AST · строки 127–130

```
129 Возвращает WorkspaceFrontend->GetUserAvatarColor(WorkspaceFrontend->GetResourceLockId(AssetPath))
```

<a id="sym-137468"></a>

## SConcertWorkspaceLockStateIndicator::GetImageBrush

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 132 · function

```
const FSlateBrush * SConcertWorkspaceLockStateIndicator::GetImageBrush() const
```

AST · строки 132–147

```
134 Объявляет — FGuid LockId = WorkspaceFrontend->GetResourceLockId(AssetPath);
135 Если (!LockId.IsValid())
137   Возвращает nullptr
139 Иначе
139   Если (LockId == WorkspaceFrontend->GetWorkspaceLockId())
141     Возвращает MyLockBrush
143   Иначе
145     Возвращает OtherLockBrush
```

<a id="sym-137469"></a>

## SConcertWorkspaceLockStateTooltip::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 172 · function

```
SConcertWorkspaceLockStateTooltip::SLATE_BEGIN_ARGS(SConcertWorkspaceLockStateTooltip)
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-137470"></a>

## SConcertWorkspaceLockStateTooltip::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 173 · prototype

```
SConcertWorkspaceLockStateTooltip::SLATE_ARGUMENT(FName,AssetPath)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-137471"></a>

## SConcertWorkspaceLockStateTooltip::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 180 · function

```
void SConcertWorkspaceLockStateTooltip::Construct(const FArguments & InArgs,TSharedPtr<FConcertWorkspaceUI> InWorkspaceFrontend)
```

AST · строки 180–192

```
182 Записывает в WorkspaceFrontend значение MoveTemp(InWorkspaceFrontend)
183 Записывает в AssetPath значение InArgs._AssetPath
184 Вызывает SetVisibility(MakeAttributeSP(this, &SConcertWorkspaceLockStateTooltip::GetTooltipVisibility))
186 Операция — ChildSlot [ SNew(STextBlock) .Text(this, &SConcertWorkspaceLockStateTooltip::GetTooltipText) .ColorAndOpacity(this, &SConcertWorkspaceLockStateTooltip::GetLockColor) ]
```

<a id="sym-137472"></a>

## SConcertWorkspaceLockStateTooltip::GetTooltipVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 195 · function

```
EVisibility SConcertWorkspaceLockStateTooltip::GetTooltipVisibility() const
```

AST · строки 195–198

```
197 Возвращает WorkspaceFrontend->GetResourceLockId(AssetPath).IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-137473"></a>

## SConcertWorkspaceLockStateTooltip::GetTooltipText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 200 · function

```
FText SConcertWorkspaceLockStateTooltip::GetTooltipText() const
```

AST · строки 200–215

```
202 Объявляет — FGuid LockId = WorkspaceFrontend->GetResourceLockId(AssetPath);
203 Если (!LockId.IsValid())
205   Возвращает FText::GetEmpty()
207 Иначе
207   Если (LockId == WorkspaceFrontend->GetWorkspaceLockId())
209     Возвращает LOCTEXT("MyLock_Tooltip", "Locked by you")
211   Иначе
213     Возвращает FText::Format(LOCTEXT("OtherLock_Tooltip", "Locked by: {0}"), WorkspaceFrontend->GetUserDescriptionText(LockId))
```

<a id="sym-137474"></a>

## SConcertWorkspaceLockStateTooltip::GetLockColor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 217 · function

```
FSlateColor SConcertWorkspaceLockStateTooltip::GetLockColor() const
```

AST · строки 217–232

```
219 Объявляет — FGuid LockId = WorkspaceFrontend->GetResourceLockId(AssetPath);
220 Если (!LockId.IsValid())
222   Возвращает FLinearColor()
224 Иначе
224   Если (LockId == WorkspaceFrontend->GetWorkspaceLockId())
226     Возвращает FConcertFrontendStyle::Get()->GetColor("Concert.Color.LocalUser")
228   Иначе
230     Возвращает FConcertFrontendStyle::Get()->GetColor("Concert.Color.OtherUser")
```

<a id="sym-137475"></a>

## TWidgetTypeTraits::SupportsInvalidation

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 245 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 245–245

```
245 Возвращает true
```

<a id="sym-137476"></a>

## SConcertWorkspaceModifiedByOtherIndicator::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 257 · function

```
SConcertWorkspaceModifiedByOtherIndicator::SLATE_BEGIN_ARGS(SConcertWorkspaceModifiedByOtherIndicator)
```

AST · строки 257–257

```
257 Пустое тело функции.
```

<a id="sym-137477"></a>

## SConcertWorkspaceModifiedByOtherIndicator::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 258 · prototype

```
SConcertWorkspaceModifiedByOtherIndicator::SLATE_ARGUMENT(FName,AssetPath)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-137478"></a>

## SConcertWorkspaceModifiedByOtherIndicator::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 265 · function

```
void SConcertWorkspaceModifiedByOtherIndicator::Construct(const FArguments & InArgs,TSharedPtr<FConcertWorkspaceUI> InWorkspaceFrontend)
```

AST · строки 265–276

```
267 Записывает в WorkspaceFrontend значение MoveTemp(InWorkspaceFrontend)
268 Записывает в AssetPath значение InArgs._AssetPath
269 Вызывает SetVisibility(MakeAttributeSP(this, &SConcertWorkspaceModifiedByOtherIndicator::GetVisibility))
271 Операция — ChildSlot [ SNew(SImage) .Image(this, &SConcertWorkspaceModifiedByOtherIndicator::GetImageBrush) ]
```

<a id="sym-137479"></a>

## SConcertWorkspaceModifiedByOtherIndicator::CacheIndicatorBrush

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 279 · function

```
void SConcertWorkspaceModifiedByOtherIndicator::CacheIndicatorBrush()
```

AST · строки 279–285

```
281 Если (ModifiedByOtherBrush == nullptr)
283   Записывает в ModifiedByOtherBrush значение FConcertFrontendStyle::Get()->GetBrush(TEXT("Concert.ModifiedByOther"))
```

<a id="sym-137480"></a>

## SConcertWorkspaceModifiedByOtherIndicator::GetVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 288 · function

```
EVisibility SConcertWorkspaceModifiedByOtherIndicator::GetVisibility() const
```

AST · строки 288–291

```
290 Возвращает WorkspaceFrontend->IsAssetModifiedByOtherClients(AssetPath) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-137481"></a>

## SConcertWorkspaceModifiedByOtherIndicator::GetImageBrush

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 293 · function

```
const FSlateBrush * SConcertWorkspaceModifiedByOtherIndicator::GetImageBrush() const
```

AST · строки 293–296

```
295 Возвращает WorkspaceFrontend->IsAssetModifiedByOtherClients(AssetPath) ? ModifiedByOtherBrush : nullptr
```

<a id="sym-137482"></a>

## SConcertWorkspaceModifiedByOtherTooltip::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 317 · function

```
SConcertWorkspaceModifiedByOtherTooltip::SLATE_BEGIN_ARGS(SConcertWorkspaceModifiedByOtherTooltip)
```

AST · строки 317–317

```
317 Пустое тело функции.
```

<a id="sym-137483"></a>

## SConcertWorkspaceModifiedByOtherTooltip::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 318 · prototype

```
SConcertWorkspaceModifiedByOtherTooltip::SLATE_ARGUMENT(FName,AssetPath)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-137484"></a>

## SConcertWorkspaceModifiedByOtherTooltip::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 325 · function

```
void SConcertWorkspaceModifiedByOtherTooltip::Construct(const FArguments & InArgs,TSharedPtr<FConcertWorkspaceUI> InWorkspaceFrontend)
```

AST · строки 325–337

```
327 Записывает в WorkspaceFrontend значение MoveTemp(InWorkspaceFrontend)
328 Записывает в AssetPath значение InArgs._AssetPath
329 Вызывает SetVisibility(MakeAttributeSP(this, &SConcertWorkspaceModifiedByOtherTooltip::GetVisibility))
331 Операция — ChildSlot [ SNew(STextBlock) .Text(this, &SConcertWorkspaceModifiedByOtherTooltip::GetTooltip) .ColorAndOpacity(this, &SConcertWorkspaceModifiedByOtherTooltip::GetToolTipColor) ]
```

<a id="sym-137485"></a>

## SConcertWorkspaceModifiedByOtherTooltip::GetVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 340 · function

```
EVisibility SConcertWorkspaceModifiedByOtherTooltip::GetVisibility() const
```

AST · строки 340–343

```
342 Возвращает WorkspaceFrontend->IsAssetModifiedByOtherClients(AssetPath) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-137486"></a>

## SConcertWorkspaceModifiedByOtherTooltip::GetTooltip

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 345 · function

```
FText SConcertWorkspaceModifiedByOtherTooltip::GetTooltip() const
```

AST · строки 345–354

```
348 Объявляет — TArray<FConcertClientInfo> ModifiedBy;
349 Объявляет — int32 ModifyByOtherCount = 0;
350 Вызывает WorkspaceFrontend->IsAssetModifiedByOtherClients(AssetPath, &ModifyByOtherCount, &ModifiedBy, 1)
351 Возвращает ModifyByOtherCount == 1 ? FText::Format(LOCTEXT("ConcertModifiedByUser_Tooltip", "Modified by {0}"), WorkspaceFrontend->GetUserDescriptionText(ModifiedBy[0])) : FText::Format(LOCTEXT("ConcertModifiedByNumUsers_Tooltip", "Modified by {0} other users"), ModifyByOtherCount)
```

<a id="sym-137487"></a>

## SConcertWorkspaceModifiedByOtherTooltip::GetToolTipColor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 356 · function

```
FSlateColor SConcertWorkspaceModifiedByOtherTooltip::GetToolTipColor() const
```

AST · строки 356–359

```
358 Возвращает WorkspaceFrontend->IsAssetModifiedByOtherClients(AssetPath) ? FConcertFrontendStyle::Get()->GetColor("Concert.Color.OtherUser") : FLinearColor()
```

<a id="sym-137488"></a>

## SConcertWorkspaceSequencerToolbarExtension::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 376 · function

```
SConcertWorkspaceSequencerToolbarExtension::SLATE_BEGIN_ARGS(SConcertWorkspaceSequencerToolbarExtension)
```

AST · строки 376–376

```
376 Пустое тело функции.
```

<a id="sym-137489"></a>

## SConcertWorkspaceSequencerToolbarExtension::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 377 · prototype

```
SConcertWorkspaceSequencerToolbarExtension::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-137490"></a>

## SConcertWorkspaceSequencerToolbarExtension::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 383 · function

```
void SConcertWorkspaceSequencerToolbarExtension::Construct(const FArguments & InArgs,TSharedPtr<FConcertWorkspaceUI> InWorkspaceFrontend)
```

AST · строки 383–502

```
385 Записывает в WorkspaceFrontend значение MoveTemp(InWorkspaceFrontend)
386 Вызывает SetVisibility(MakeAttributeSP(this, &SConcertWorkspaceSequencerToolbarExtension::GetVisibility))
388 Объявляет — FToolBarBuilder ToolbarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None, TSharedPtr<FExtender>(), true);
390 Вызывает ToolbarBuilder.BeginSection("Concert Sequencer")
393 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([]() { TSharedPtr<IConcertSyncClient> SyncClientPin = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")); if (SyncClientPin && SyncClientPin->GetSequencerManager()) { IConcertClientSequencerManager* SequencerManager = SyncClientPin->GetSequencerManager(); SequencerManager->SetSequencerPlaybackSync(!SequencerManager->IsSequencerPlaybackSyncEnabled()); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { TSharedPtr<IConcertSyncClient> SyncClientPin = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")); return SyncClientPin.IsValid() && SyncClientPin->GetSequencerManager() && SyncClientPin->GetSequencerManager()->IsSequencerPlaybackSyncEnabled(); }) ), NAME_None, LOCTEXT("TogglePlaybackSyncLabel", "Playback Sync"), LOCTEXT("TogglePlaybackSyncTooltip", "Toggle Multi-User Playback Sync. If the option is enabled, playback and scrubbing of Sequencer will be synchronized across all users in a Multi-Users session if they have that sequence open and this option enabled."), FSlateIcon(FConcertFrontendStyle::GetStyleSetName(), "Concert.Sequencer.SyncTimeline", "Concert.Sequencer.SyncTimeline.Small"), EUserInterfaceActionType::ToggleButton )
419 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([]() { TSharedPtr<IConcertSyncClient> SyncClientPin = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")); if (SyncClientPin && SyncClientPin->GetSequencerManager()) { IConcertClientSequencerManager* SequencerManager = SyncClientPin->GetSequencerManager(); SequencerManager->SetUnrelatedSequencerTimelineSync(!SequencerManager->IsUnrelatedSequencerTimelineSyncEnabled()); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { TSharedPtr<IConcertSyncClient> SyncClientPin = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")); return SyncClientPin.IsValid() && SyncClientPin->GetSequencerManager() && SyncClientPin->GetSequencerManager()->IsUnrelatedSequencerTimelineSyncEnabled(); }) ), NAME_None, LOCTEXT("ToggleUnrelatedTimelineSyncLabel", "Unrelated Timeline Sync"), LOCTEXT("ToggleUnrelatedTimelineSyncTooltip", "Toggle Multi-User Unrelated Timeline Sync. If the option is enabled, playback and scrubbing of Sequencer will be synchronized when receiving any other user time sync from any sequence."), FSlateIcon(FConcertFrontendStyle::GetStyleSetName(), "Concert.Sequencer.SyncUnrelated", "Concert.Sequencer.SyncUnrelated.Small"), EUserInterfaceActionType::ToggleButton )
445 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([]() { TSharedPtr<IConcertSyncClient> SyncClientPin = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")); if (SyncClientPin && SyncClientPin->GetSequencerManager()) { IConcertClientSequencerManager* SequencerManager = SyncClientPin->GetSequencerManager(); SequencerManager->SetSequencerRemoteOpen(!SequencerManager->IsSequencerRemoteOpenEnabled()); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { TSharedPtr<IConcertSyncClient> SyncClientPin = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")); return SyncClientPin.IsValid() && SyncClientPin->GetSequencerManager() && SyncClientPin->GetSequencerManager()->IsSequencerRemoteOpenEnabled(); }) ), NAME_None, LOCTEXT("ToggleRemoteOpenLabel", "Remote Open"), LOCTEXT("ToggleRemoteOpenTooltip", "Toggle Multi-User Remote Open. If the option is enabled, opening a sequence will open the same sequence on all users in the Multi-User session that also have this option enabled."), FSlateIcon(FConcertFrontendStyle::GetStyleSetName(), "Concert.Sequencer.SyncSequence", "Concert.Sequencer.SyncSequence.Small"), EUserInterfaceActionType::ToggleButton )
471 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([]() { TSharedPtr<IConcertSyncClient> SyncClientPin = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")); if (SyncClientPin && SyncClientPin->GetSequencerManager()) { IConcertClientSequencerManager* SequencerManager = SyncClientPin->GetSequencerManager(); SequencerManager->SetSequencerRemoteClose(!SequencerManager->IsSequencerRemoteCloseEnabled()); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { TSharedPtr<IConcertSyncClient> SyncClientPin = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")); return SyncClientPin.IsValid() && SyncClientPin->GetSequencerManager() && SyncClientPin->GetSequencerManager()->IsSequencerRemoteCloseEnabled(); }) ), NAME_None, LOCTEXT("ToggleRemoteCloseLabel", "Remote Close"), LOCTEXT("ToggleRemoteCloseTooltip", "Toggle Multi-User Remote Close. If the option is enabled, any open Sequencers for a sequence will be closed when another user in the Multi-User session closes that sequence."), FSlateIcon(FConcertFrontendStyle::GetStyleSetName(), "Concert.Sequencer.SyncSequence", "Concert.Sequencer.SyncSequence.Small"), EUserInterfaceActionType::ToggleButton )
496 Вызывает ToolbarBuilder.EndSection()
498 Операция — ChildSlot [ ToolbarBuilder.MakeWidget() ]
```

<a id="sym-137491"></a>

## SConcertWorkspaceSequencerToolbarExtension::Construct::__anon7b7a7a4c0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 396 · function

```
SConcertWorkspaceSequencerToolbarExtension::Construct::__anon7b7a7a4c0102()
```

Лямбда AST · строки 396–403

```
395 Захват лямбды — []
397 Объявляет — TSharedPtr<IConcertSyncClient> SyncClientPin = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
398 Если (SyncClientPin && SyncClientPin->GetSequencerManager())
400   Объявляет — IConcertClientSequencerManager* SequencerManager = SyncClientPin->GetSequencerManager();
401   Вызывает SequencerManager->SetSequencerPlaybackSync(!SequencerManager->IsSequencerPlaybackSyncEnabled())
```

<a id="sym-137492"></a>

## SConcertWorkspaceSequencerToolbarExtension::Construct::__anon7b7a7a4c0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 406 · function

```
SConcertWorkspaceSequencerToolbarExtension::Construct::__anon7b7a7a4c0202()
```

Лямбда AST · строки 406–409

```
405 Захват лямбды — []
407 Объявляет — TSharedPtr<IConcertSyncClient> SyncClientPin = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
408 Возвращает SyncClientPin.IsValid() && SyncClientPin->GetSequencerManager() && SyncClientPin->GetSequencerManager()->IsSequencerPlaybackSyncEnabled()
```

<a id="sym-137493"></a>

## SConcertWorkspaceSequencerToolbarExtension::Construct::__anon7b7a7a4c0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 422 · function

```
SConcertWorkspaceSequencerToolbarExtension::Construct::__anon7b7a7a4c0302()
```

Лямбда AST · строки 422–429

```
421 Захват лямбды — []
423 Объявляет — TSharedPtr<IConcertSyncClient> SyncClientPin = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
424 Если (SyncClientPin && SyncClientPin->GetSequencerManager())
426   Объявляет — IConcertClientSequencerManager* SequencerManager = SyncClientPin->GetSequencerManager();
427   Вызывает SequencerManager->SetUnrelatedSequencerTimelineSync(!SequencerManager->IsUnrelatedSequencerTimelineSyncEnabled())
```

<a id="sym-137494"></a>

## SConcertWorkspaceSequencerToolbarExtension::Construct::__anon7b7a7a4c0402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 432 · function

```
SConcertWorkspaceSequencerToolbarExtension::Construct::__anon7b7a7a4c0402()
```

Лямбда AST · строки 432–435

```
431 Захват лямбды — []
433 Объявляет — TSharedPtr<IConcertSyncClient> SyncClientPin = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
434 Возвращает SyncClientPin.IsValid() && SyncClientPin->GetSequencerManager() && SyncClientPin->GetSequencerManager()->IsUnrelatedSequencerTimelineSyncEnabled()
```

<a id="sym-137495"></a>

## SConcertWorkspaceSequencerToolbarExtension::Construct::__anon7b7a7a4c0502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 448 · function

```
SConcertWorkspaceSequencerToolbarExtension::Construct::__anon7b7a7a4c0502()
```

Лямбда AST · строки 448–455

```
447 Захват лямбды — []
449 Объявляет — TSharedPtr<IConcertSyncClient> SyncClientPin = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
450 Если (SyncClientPin && SyncClientPin->GetSequencerManager())
452   Объявляет — IConcertClientSequencerManager* SequencerManager = SyncClientPin->GetSequencerManager();
453   Вызывает SequencerManager->SetSequencerRemoteOpen(!SequencerManager->IsSequencerRemoteOpenEnabled())
```

<a id="sym-137496"></a>

## SConcertWorkspaceSequencerToolbarExtension::Construct::__anon7b7a7a4c0602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 458 · function

```
SConcertWorkspaceSequencerToolbarExtension::Construct::__anon7b7a7a4c0602()
```

Лямбда AST · строки 458–461

```
457 Захват лямбды — []
459 Объявляет — TSharedPtr<IConcertSyncClient> SyncClientPin = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
460 Возвращает SyncClientPin.IsValid() && SyncClientPin->GetSequencerManager() && SyncClientPin->GetSequencerManager()->IsSequencerRemoteOpenEnabled()
```

<a id="sym-137497"></a>

## SConcertWorkspaceSequencerToolbarExtension::Construct::__anon7b7a7a4c0702

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 474 · function

```
SConcertWorkspaceSequencerToolbarExtension::Construct::__anon7b7a7a4c0702()
```

Лямбда AST · строки 474–481

```
473 Захват лямбды — []
475 Объявляет — TSharedPtr<IConcertSyncClient> SyncClientPin = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
476 Если (SyncClientPin && SyncClientPin->GetSequencerManager())
478   Объявляет — IConcertClientSequencerManager* SequencerManager = SyncClientPin->GetSequencerManager();
479   Вызывает SequencerManager->SetSequencerRemoteClose(!SequencerManager->IsSequencerRemoteCloseEnabled())
```

<a id="sym-137498"></a>

## SConcertWorkspaceSequencerToolbarExtension::Construct::__anon7b7a7a4c0802

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 484 · function

```
SConcertWorkspaceSequencerToolbarExtension::Construct::__anon7b7a7a4c0802()
```

Лямбда AST · строки 484–487

```
483 Захват лямбды — []
485 Объявляет — TSharedPtr<IConcertSyncClient> SyncClientPin = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
486 Возвращает SyncClientPin.IsValid() && SyncClientPin->GetSequencerManager() && SyncClientPin->GetSequencerManager()->IsSequencerRemoteCloseEnabled()
```

<a id="sym-137499"></a>

## SConcertWorkspaceSequencerToolbarExtension::GetVisibility

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 505 · function

```
EVisibility SConcertWorkspaceSequencerToolbarExtension::GetVisibility() const
```

AST · строки 505–508

```
507 Возвращает WorkspaceFrontend->ClientWorkspace.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-137500"></a>

## FConcertWorkspaceUI::FConcertWorkspaceUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 527 · function

```
FConcertWorkspaceUI::FConcertWorkspaceUI()
```

AST · строки 527–566

```
530 Если (FContentBrowserModule* ContentBrowserModule = FModuleManager::Get().GetModulePtr<FContentBrowserModule>(TEXT("ContentBrowser")))
533   Вызывает SConcertWorkspaceLockStateIndicator::CacheIndicatorBrushes()
534   Вызывает SConcertWorkspaceModifiedByOtherIndicator::CacheIndicatorBrush()
537   Вызывает ContentBrowserAssetExtraStateDelegateHandles.Emplace(ContentBrowserModule->AddAssetViewExtraStateGenerator(FAssetViewExtraStateGenerator( FOnGenerateAssetViewExtraStateIndicators::CreateRaw(this, &FConcertWorkspaceUI::OnGenerateAssetViewLockStateIcons), FOnGenerateAssetViewExtraStateIndicators::CreateRaw(this, &FConcertWorkspaceUI::OnGenerateAssetViewLockStateTooltip) )))
543   Вызывает ContentBrowserAssetExtraStateDelegateHandles.Emplace(ContentBrowserModule->AddAssetViewExtraStateGenerator(FAssetViewExtraStateGenerator( FOnGenerateAssetViewExtraStateIndicators::CreateRaw(this, &FConcertWorkspaceUI::OnGenerateAssetViewModifiedByOtherIcon), FOnGenerateAssetViewExtraStateIndicators::CreateRaw(this, &FConcertWorkspaceUI::OnGenerateAssetViewModifiedByOtherTooltip) )))
550 Если (ISequencerModule* SequencerModulePtr = FModuleManager::Get().GetModulePtr<ISequencerModule>(TEXT("Sequencer")))
552   Записывает в OnPreSequencerInitHandle значение SequencerModulePtr->RegisterOnPreSequencerInit(FOnPreSequencerInit::FDelegate::CreateRaw(this, &FConcertWorkspaceUI::OnPreSequencerInit))
555 Записывает в AssetHistoryLayout значение FTabManager::NewLayout("ConcertAssetHistory_Layout") ->AddArea ( FTabManager::NewArea(700, 700) ->SetOrientation(EOrientation::Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(ConcertHistoryTabName, ETabState::ClosedTab) ) )
```

<a id="sym-137501"></a>

## FConcertWorkspaceUI::~FConcertWorkspaceUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 568 · function

```
FConcertWorkspaceUI::~FConcertWorkspaceUI()
```

AST · строки 568–589

```
571 Объявляет — FContentBrowserModule* ContentBrowserModule = FModuleManager::Get().GetModulePtr<FContentBrowserModule>(TEXT("ContentBrowser"));
573 Если (ContentBrowserModule)
575   Перебор — for (const FDelegateHandle& DelegateHandle : ContentBrowserAssetExtraStateDelegateHandles)
577     Если (DelegateHandle.IsValid())
579       Вызывает ContentBrowserModule->RemoveAssetViewExtraStateGenerator(DelegateHandle)
585 Если (ISequencerModule* SequencerModulePtr = FModuleManager::Get().GetModulePtr<ISequencerModule>(TEXT("Sequencer")))
587   Вызывает SequencerModulePtr->UnregisterOnPreSequencerInit(OnPreSequencerInitHandle)
```

<a id="sym-137502"></a>

## FConcertWorkspaceUI::InstallWorkspaceExtensions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 591 · function

```
void FConcertWorkspaceUI::InstallWorkspaceExtensions(TWeakPtr<IConcertClientWorkspace> InClientWorkspace,TWeakPtr<IConcertSyncClient> InSyncClient)
```

AST · строки 591–603

```
593 Вызывает UninstallWorspaceExtensions()
594 Записывает в ClientWorkspace значение InClientWorkspace
595 Записывает в SyncClient значение InSyncClient
597 Вызывает ExtendToolbarWithSourceControlMenu()
598 Вызывает ExtendAssetContextMenuOptions()
601 Вызывает UPackage::PackageMarkedDirtyEvent.AddRaw(this, &FConcertWorkspaceUI::OnMarkPackageDirty)
602 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FConcertWorkspaceUI::OnEndFrame)
```

<a id="sym-137503"></a>

## FConcertWorkspaceUI::UninstallWorspaceExtensions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 605 · function

```
void FConcertWorkspaceUI::UninstallWorspaceExtensions()
```

AST · строки 605–623

```
608 Объявляет — FContentBrowserModule* ContentBrowserModule = FModuleManager::Get().GetModulePtr<FContentBrowserModule>(TEXT("ContentBrowser"));
609 Если (ContentBrowserAssetExtenderDelegateHandle.IsValid() && ContentBrowserModule)
611   Вызывает ContentBrowserModule->GetAllAssetViewContextMenuExtenders().RemoveAll([DelegateHandle = ContentBrowserAssetExtenderDelegateHandle](const FContentBrowserMenuExtender_SelectedAssets& Delegate) { return Delegate.GetHandle() == DelegateHandle; })
612   Вызывает ContentBrowserAssetExtenderDelegateHandle.Reset()
615 Вызывает UToolMenus::Get()->UnregisterOwnerByName(ConcertSourceControlMenuOwnerName)
616 Вызывает UToolMenus::Get()->UnregisterOwnerByName(ConcertAssetActionsMenuOwnerName)
619 Вызывает UPackage::PackageMarkedDirtyEvent.RemoveAll(this)
620 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
622 Вызывает ClientWorkspace.Reset()
```

<a id="sym-137504"></a>

## FConcertWorkspaceUI::UninstallWorspaceExtensions::__anon7b7a7a4c0902

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 611 · function

```
FConcertWorkspaceUI::UninstallWorspaceExtensions::__anon7b7a7a4c0902(const FContentBrowserMenuExtender_SelectedAssets& Delegate)
```

Лямбда AST · строки 611–611

```
611 Захват лямбды — [DelegateHandle = ContentBrowserAssetExtenderDelegateHandle]
611 Возвращает Delegate.GetHandle() == DelegateHandle
```

<a id="sym-137505"></a>

## FConcertWorkspaceUI::HasSessionChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 625 · function

```
bool FConcertWorkspaceUI::HasSessionChanges() const
```

AST · строки 625–629

```
627 Объявляет — TSharedPtr<IConcertClientWorkspace> ClientWorkspacePin = ClientWorkspace.Pin();
628 Возвращает ClientWorkspacePin.IsValid() && ClientWorkspacePin->HasSessionChanges()
```

<a id="sym-137506"></a>

## UE::ConcertWorkspaceUI::Private::ShouldContinueWithSendReceiveState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 633 · function

```
bool UE::ConcertWorkspaceUI::Private::ShouldContinueWithSendReceiveState(EConcertSendReceiveState SendReceiveState)
```

AST · строки 633–656

```
635 Если (SendReceiveState == EConcertSendReceiveState::Default)
637   Возвращает true
640 Объявляет — FText WarningMsg;
641 Если (SendReceiveState == EConcertSendReceiveState::SendOnly)
643   Записывает в WarningMsg значение LOCTEXT("PersistInNonDefaultStateSendOnly", "You are about to persist a session in send only mode.  Changes from other clients may not be included.  Continue?")
645 Иначе
645   Если (SendReceiveState == EConcertSendReceiveState::ReceiveOnly)
647     Записывает в WarningMsg значение LOCTEXT("PersistInNonDefaultStateReceiveOnly", "You are about to persist a session in receive only mode.  Your changes have not been sent to other clients.  Continue?")
649   Иначе
651     Вызывает checkNoEntry()
653 Объявляет — EAppReturnType::Type RetType = FMessageDialog::Open(EAppMsgType::YesNo, EAppReturnType::No, WarningMsg);
655 Возвращает RetType == EAppReturnType::Yes
```

<a id="sym-137507"></a>

## FConcertWorkspaceUI::PromptPersistSessionChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 659 · function

```
bool FConcertWorkspaceUI::PromptPersistSessionChanges()
```

AST · строки 659–754

```
661 Объявляет — TSharedPtr<IConcertClientWorkspace> ClientWorkspacePin = ClientWorkspace.Pin();
662 Объявляет — TArray<TSharedPtr<FConcertPersistItem>> PersistItems;
663 Если (ClientWorkspacePin.IsValid())
665   Объявляет — IConcertClientSession& Session = ClientWorkspacePin->GetSession();
666   Если (!UE::ConcertWorkspaceUI::Private::ShouldContinueWithSendReceiveState(Session.GetSendReceiveState()))
668     Возвращает false
672   Объявляет — TArray<FString> PackageFilenames;
673   Объявляет — TArray<FName> PackageNames;
674   Объявляет — TArray<FSourceControlStateRef> States;
675   Объявляет — TArray<FName> CandidatePackages = ClientWorkspacePin->GatherSessionChanges();
676   Перебор — for (FName PackageName : CandidatePackages)
678     Если (TOptional<FString> PackagePath = ClientWorkspacePin->GetValidPackageSessionPath(PackageName))
680       Вызывает PackageFilenames.Add(PackagePath.GetValue())
681       Вызывает PackageNames.Add(PackageName)
685   Объявляет — ECommandResult::Type Result = ISourceControlModule::Get().GetProvider().GetState(PackageFilenames, States, EStateCacheUsage::ForceUpdate);
687   Вызывает ensure(Result == ECommandResult::Succeeded)
690   Цикл — for (int32 Index = 0; Index < PackageNames.Num(); ++Index)
692     Вызывает PersistItems.Add(MakeShared<FConcertPersistItem>(PackageNames[Index], States[Index]))
696 Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow) .Title(LOCTEXT("PersistSubmitWindowTitle", "Persist & Submit Files")) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(600, 600)) .SupportsMaximize(true) .SupportsMinimize(false);
703 Объявляет — TSharedRef<SConcertSandboxPersistWidget> PersistWidget = SNew(SConcertSandboxPersistWidget) .ParentWindow(NewWindow) .Items(PersistItems);
708 Вызывает NewWindow->SetContent( PersistWidget )
711 Вызывает FSlateApplication::Get().AddModalWindow(NewWindow, nullptr)
714 Если (!PersistWidget->IsDialogConfirmed())
716   Возвращает false
718 Объявляет — FConcertPersistCommand PersistCmd = PersistWidget->GetPersistCommand();
721 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
722 Записывает в NotificationConfig.bKeepOpenOnFailure значение true
723 Записывает в NotificationConfig.LogCategory значение &LogConcert
724 Записывает в NotificationConfig.TitleText значение LOCTEXT("PersistingChanges", "Persisting Session Changes")
725 Объявляет — FAsyncTaskNotification Notification(NotificationConfig);
726 Объявляет — FText NotificationSub;
728 Объявляет — FPersistResult PersistResult = ClientWorkspacePin->PersistSessionChanges( {PersistCmd.PackagesToPersist, PersistCmd.bShouldMakeFilesWritable});
731 Объявляет — bool bSuccess = PersistResult.PersistStatus == EPersistStatus::Success;
732 Если (bSuccess)
734   Записывает в bSuccess значение SubmitChangelist(PersistCmd, NotificationSub)
736 Иначе
738   Записывает в NotificationSub значение FText::Format( LOCTEXT("FailedPersistNotification", "Failed to persist session files. Reported {0} {0}|plural(one=error,other=errors)."), PersistResult.FailureReasons.Num())
741   Объявляет — FMessageLog ConcertLog("Concert");
742   Перебор — for (const FText& Failure : PersistResult.FailureReasons)
744     Вызывает ConcertLog.Error(Failure)
748 Вызывает Notification.SetProgressText(LOCTEXT("SeeMessageLog", "See Message Log"))
749 Вызывает Notification.SetComplete(bSuccess ? LOCTEXT("PersistChangeSuccessHeader", "Successfully Persisted Session Changes") : LOCTEXT("PersistChangeFailedHeader", "Failed to Persist Session Changes"), NotificationSub, bSuccess)
753 Возвращает true
```

<a id="sym-137508"></a>

## FConcertWorkspaceUI::SubmitChangelist

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 756 · function

```
bool FConcertWorkspaceUI::SubmitChangelist(const FConcertPersistCommand & PersistCommand,FText & OperationMessage)
```

AST · строки 756–813

```
758 Если (!PersistCommand.bShouldSubmit || PersistCommand.FilesToPersist.Num() == 0)
760   Записывает в OperationMessage значение LOCTEXT("PersistChangeSuccess", "Succesfully persisted session files")
761   Возвращает true
764 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
767 Вызывает SourceControlHelpers::RevertUnchangedFiles(SourceControlProvider, PersistCommand.FilesToPersist)
770 Объявляет — TSharedPtr<FUpdateStatus, ESPMode::ThreadSafe> UpdateStatusOp = ISourceControlOperation::Create<FUpdateStatus>();
771 Вызывает UpdateStatusOp->SetUpdateModifiedState(true)
772 Вызывает SourceControlProvider.Execute(UpdateStatusOp.ToSharedRef(), PersistCommand.FilesToPersist)
775 Объявляет — TArray<FString> FilesToSubmit;
776 Вызывает FilesToSubmit.Reserve(PersistCommand.FilesToPersist.Num())
777 Перебор — for (const FString& File : PersistCommand.FilesToPersist)
779   Объявляет — FSourceControlStatePtr FileState = SourceControlProvider.GetState(File, EStateCacheUsage::Use);
780   Если (FileState.IsValid() && (FileState->IsAdded() || FileState->IsDeleted() || FileState->IsModified() || (SourceControlProvider.UsesCheckout() && FileState->IsCheckedOut()) ))
787     Вызывает FilesToSubmit.Add(File)
792 Объявляет — bool bCheckinSuccess = false;
793 Если (FilesToSubmit.Num() > 0)
795   Объявляет — TSharedRef<FCheckIn, ESPMode::ThreadSafe> CheckInOperation = ISourceControlOperation::Create<FCheckIn>();
796   Вызывает CheckInOperation->SetDescription(PersistCommand.ChangelistDescription)
798   Записывает в bCheckinSuccess значение SourceControlProvider.Execute(CheckInOperation, FilesToSubmit) == ECommandResult::Succeeded
799   Если (bCheckinSuccess)
801     Записывает в OperationMessage значение CheckInOperation->GetSuccessMessage()
803   Иначе
805     Записывает в OperationMessage значение LOCTEXT("SourceControlSubmitFailed", "Failed to check in persisted files!")
808 Иначе
810   Записывает в OperationMessage значение LOCTEXT("SourceControlNoSubmitFail", "No file to submit after persisting!")
812 Возвращает bCheckinSuccess
```

<a id="sym-137509"></a>

## FConcertWorkspaceUI::GetUserDescriptionText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 815 · function

```
FText FConcertWorkspaceUI::GetUserDescriptionText(const FGuid & ClientId) const
```

AST · строки 815–826

```
817 Если (TSharedPtr<IConcertClientWorkspace> ClientWorkspacePin = ClientWorkspace.Pin())
819   Объявляет — FConcertSessionClientInfo ClientSessionInfo;
820   Если (ClientWorkspacePin->GetSession().FindSessionClient(ClientId, ClientSessionInfo))
822     Возвращает GetUserDescriptionText(ClientSessionInfo.ClientInfo)
825 Возвращает FText()
```

<a id="sym-137510"></a>

## FConcertWorkspaceUI::GetUserDescriptionText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 828 · function

```
FText FConcertWorkspaceUI::GetUserDescriptionText(const FConcertClientInfo & ClientInfo) const
```

AST · строки 828–833

```
830 Возвращает (ClientInfo.DisplayName != ClientInfo.UserName) ? FText::Format(LOCTEXT("ConcertUserDisplayNameOnDevice", "'{0}' ({1}) on {2}"), FText::FromString(ClientInfo.DisplayName), FText::FromString(ClientInfo.UserName), FText::FromString(ClientInfo.DeviceName)) : FText::Format(LOCTEXT("ConcertUserNameOnDevice", "'{0}' on {1}"), FText::FromString(ClientInfo.DisplayName), FText::FromString(ClientInfo.DeviceName))
```

<a id="sym-137511"></a>

## FConcertWorkspaceUI::GetUserAvatarColor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 835 · function

```
FLinearColor FConcertWorkspaceUI::GetUserAvatarColor(const FGuid & ClientId) const
```

AST · строки 835–852

```
837 Если (TSharedPtr<IConcertClientWorkspace> ClientWorkspacePin = ClientWorkspace.Pin())
839   Если (ClientWorkspacePin->GetSession().GetLocalClientInfo().InstanceInfo.InstanceId == ClientId)
841     Возвращает ClientWorkspacePin->GetSession().GetLocalClientInfo().AvatarColor
844   Объявляет — FConcertSessionClientInfo ClientSessionInfo;
845   Если (ClientWorkspacePin->GetSession().FindSessionClient(ClientId, ClientSessionInfo))
847     Возвращает ClientSessionInfo.ClientInfo.AvatarColor
851 Возвращает FLinearColor::Transparent
```

<a id="sym-137512"></a>

## FConcertWorkspaceUI::GetWorkspaceLockId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 854 · function

```
FGuid FConcertWorkspaceUI::GetWorkspaceLockId() const
```

AST · строки 854–862

```
856 Объявляет — TSharedPtr<IConcertClientWorkspace> ClientWorkspacePin = ClientWorkspace.Pin();
857 Если (ClientWorkspacePin.IsValid())
859   Возвращает ClientWorkspacePin->GetWorkspaceLockId()
861 Возвращает FGuid()
```

<a id="sym-137513"></a>

## FConcertWorkspaceUI::GetResourceLockId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 864 · function

```
FGuid FConcertWorkspaceUI::GetResourceLockId(const FName InResourceName) const
```

AST · строки 864–872

```
866 Объявляет — TSharedPtr<IConcertClientWorkspace> ClientWorkspacePin = ClientWorkspace.Pin();
867 Если (ClientWorkspacePin.IsValid())
869   Возвращает ClientWorkspacePin->GetResourceLockId(InResourceName)
871 Возвращает FGuid()
```

<a id="sym-137514"></a>

## FConcertWorkspaceUI::CanLockResources

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 874 · function

```
bool FConcertWorkspaceUI::CanLockResources(TArray<FName> InResourceNames) const
```

AST · строки 874–878

```
876 Объявляет — TSharedPtr<IConcertClientWorkspace> ClientWorkspacePin = ClientWorkspace.Pin();
877 Возвращает ClientWorkspacePin.IsValid() && ClientWorkspacePin->AreResourcesLockedBy(InResourceNames, FGuid())
```

<a id="sym-137515"></a>

## FConcertWorkspaceUI::CanUnlockResources

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 880 · function

```
bool FConcertWorkspaceUI::CanUnlockResources(TArray<FName> InResourceNames) const
```

AST · строки 880–884

```
882 Объявляет — TSharedPtr<IConcertClientWorkspace> ClientWorkspacePin = ClientWorkspace.Pin();
883 Возвращает ClientWorkspacePin.IsValid() && ClientWorkspacePin->AreResourcesLockedBy(InResourceNames, ClientWorkspacePin->GetWorkspaceLockId())
```

<a id="sym-137516"></a>

## FConcertWorkspaceUI::ExecuteLockResources

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 886 · function

```
void FConcertWorkspaceUI::ExecuteLockResources(TArray<FName> InResourceNames)
```

AST · строки 886–893

```
888 Объявляет — TSharedPtr<IConcertClientWorkspace> ClientWorkspacePin = ClientWorkspace.Pin();
889 Если (ClientWorkspacePin.IsValid())
891   Вызывает ClientWorkspacePin->LockResources(MoveTemp(InResourceNames))
```

<a id="sym-137517"></a>

## FConcertWorkspaceUI::ExecuteUnlockResources

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 895 · function

```
void FConcertWorkspaceUI::ExecuteUnlockResources(TArray<FName> InResourceNames)
```

AST · строки 895–902

```
897 Объявляет — TSharedPtr<IConcertClientWorkspace> ClientWorkspacePin = ClientWorkspace.Pin();
898 Если (ClientWorkspacePin.IsValid())
900   Вызывает ClientWorkspacePin->UnlockResources(MoveTemp(InResourceNames))
```

<a id="sym-137518"></a>

## FConcertWorkspaceUI::ExecuteViewHistory

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 904 · function

```
void FConcertWorkspaceUI::ExecuteViewHistory(TArray<FName> InResourceNames)
```

AST · строки 904–917

```
906 Если (const TSharedPtr<IConcertSyncClient> ClientPin = SyncClient.Pin())
908   Вызывает FGlobalTabmanager::Get()->RestoreFrom(AssetHistoryLayout.ToSharedRef(), nullptr)
910   Объявляет — const TSharedRef<IConcertSyncClient> ClientRef = ClientPin.ToSharedRef();
911   Перебор — for (const FName& ResourceName : InResourceNames)
913     Вызывает FGlobalTabmanager::Get()->InsertNewDocumentTab(ConcertHistoryTabName, FTabManager::ESearchPreference::PreferLiveTab, CreateHistoryTab(ResourceName, ClientRef))
```

<a id="sym-137519"></a>

## FConcertWorkspaceUI::IsAssetModifiedByOtherClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 919 · function

```
bool FConcertWorkspaceUI::IsAssetModifiedByOtherClients(const FName & AssetName,int32 * OutOtherClientsWithModifNum,TArray<FConcertClientInfo> * OutOtherClientsWithModifInfo,int32 OtherClientsWithModifMaxFetchNum) const
```

AST · строки 919–927

```
921 Если (TSharedPtr<IConcertClientWorkspace> ClientWorkspacePin = ClientWorkspace.Pin())
923   Возвращает ClientWorkspacePin->IsAssetModifiedByOtherClients(AssetName, OutOtherClientsWithModifNum, OutOtherClientsWithModifInfo, OtherClientsWithModifMaxFetchNum)
926 Возвращает false
```

<a id="sym-137520"></a>

## FConcertWorkspaceUI::OnEndFrame

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 929 · function

```
void FConcertWorkspaceUI::OnEndFrame()
```

Передаёт управление PerFramePackageDirtyList.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 929–932

```
931 Вызывает PerFramePackageDirtyList.Reset()
```

<a id="sym-137521"></a>

## FConcertWorkspaceUI::OnMarkPackageDirty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 934 · function

```
void FConcertWorkspaceUI::OnMarkPackageDirty(UPackage * InPackage,bool)
```

AST · строки 934–982

```
936 Если (PerFramePackageDirtyList.Contains(InPackage->GetFName()))
943   Завершает вызов без значения
946 Объявляет — TSharedPtr<IConcertClientWorkspace> ClientWorkspacePin = ClientWorkspace.Pin();
947 Если (ClientWorkspacePin.IsValid() && !ClientWorkspacePin->ShouldIgnorePackageDirtyEvent(InPackage) && !ClientWorkspacePin->HasLiveTransactionSupport(InPackage))
951   Объявляет — FGuid ResourceLockId = ClientWorkspacePin->GetResourceLockId(InPackage->GetFName());
954   Если (!ResourceLockId.IsValid())
956     Вызывает ClientWorkspacePin->LockResources({ InPackage->GetFName() })
959   Иначе
959     Если (ResourceLockId != ClientWorkspacePin->GetWorkspaceLockId())
961       Объявляет — FFormatNamedArguments Args;
962       Вызывает Args.Add(TEXT("Asset"), FText::FromName(InPackage->GetFName()))
963       Вызывает Args.Add(TEXT("User"), GetUserDescriptionText(ResourceLockId))
964       Объявляет — FText ErrorText = FText::Format(LOCTEXT("EditLockedNotification", "{Asset} is currently locked by {User}"), Args);
966       Если (!EditLockedNotificationWeakPtr.IsValid())
968         Объявляет — FNotificationInfo ErrorNotification(ErrorText);
969         Записывает в ErrorNotification.bFireAndForget значение true
970         Записывает в ErrorNotification.bUseLargeFont значение false
971         Записывает в ErrorNotification.ExpireDuration значение 6.0f
972         Записывает в EditLockedNotificationWeakPtr значение FSlateNotificationManager::Get().AddNotification(ErrorNotification)
974       Иначе
976         Вызывает EditLockedNotificationWeakPtr.Pin()->SetText(ErrorText)
977         Вызывает EditLockedNotificationWeakPtr.Pin()->ExpireAndFadeout()
981 Вызывает PerFramePackageDirtyList.Add(InPackage->GetFName())
```

<a id="sym-137522"></a>

## FConcertWorkspaceUI::ExtendToolbarWithSourceControlMenu

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 984 · function

```
void FConcertWorkspaceUI::ExtendToolbarWithSourceControlMenu()
```

AST · строки 984–1004

```
986 Объявляет — const FToolMenuOwnerScoped SourceControlMenuOwner(ConcertSourceControlMenuOwnerName);
988 Объявляет — UToolMenu* const SourceControlMenu = UToolMenus::Get()->ExtendMenu("StatusBar.ToolBar.SourceControl");
989 Объявляет — FToolMenuSection& Section = SourceControlMenu->FindOrAddSection("SourceControlMenu");
991 Вызывает Section.AddMenuEntry( ConcertPersistSessionChangesMenuEntryName, LOCTEXT("ConcertWVPersist", "Persist Session Changes..."), LOCTEXT("ConcertWVPersistTooltip", "Persist the session changes and prepare the files for revision control submission."), FSlateIcon(FConcertFrontendStyle::GetStyleSetName(), "Concert.Persist"), FUIAction(FExecuteAction::CreateLambda([Weak = TWeakPtr<FConcertWorkspaceUI>(AsShared())]() { if (TSharedPtr<FConcertWorkspaceUI> PinThis = Weak.Pin()) { PinThis->PromptPersistSessionChanges(); // Required to adapt the function signature. } })) )
```

<a id="sym-137523"></a>

## FConcertWorkspaceUI::ExtendToolbarWithSourceControlMenu::__anon7b7a7a4c0a02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 997 · function

```
FConcertWorkspaceUI::ExtendToolbarWithSourceControlMenu::__anon7b7a7a4c0a02()
```

Лямбда AST · строки 997–1002

```
996 Захват лямбды — [Weak = TWeakPtr<FConcertWorkspaceUI>(AsShared())]
998 Если (TSharedPtr<FConcertWorkspaceUI> PinThis = Weak.Pin())
1000   Вызывает PinThis->PromptPersistSessionChanges()
```

<a id="sym-137524"></a>

## FConcertWorkspaceUI::ExtendAssetContextMenuOptions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 1006 · function

```
void FConcertWorkspaceUI::ExtendAssetContextMenuOptions()
```

AST · строки 1006–1035

```
1008 Объявляет — const FToolMenuOwnerScoped SourceControlMenuOwner(ConcertAssetActionsMenuOwnerName);
1009 Объявляет — UToolMenu* const Menu = UToolMenus::Get()->ExtendMenu(AssetActionSectionNameToExtend);
1010 Объявляет — FToolMenuSection& Section = Menu->AddSection(ConcertAssetActionsSectionName, LOCTEXT("MultiUserSectionLabel", "Multi-User"));
1011 Вызывает Section.AddDynamicEntry(ConcertAssetActionsDynamicEntryName, FNewToolMenuSectionDelegate::CreateLambda([WeakThis = TWeakPtr<FConcertWorkspaceUI>(AsShared())](FToolMenuSection& InSection) { const TSharedPtr<FConcertWorkspaceUI> PinThis = WeakThis.Pin(); UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>(); if (!Context || !Context->bCanBeModified || Context->SelectedAssets.Num() == 0 || !ensure(PinThis)) { return; } TArray<FName> TransformedAssets; Algo::Transform(Context->SelectedAssets, TransformedAssets, [](const FAssetData& AssetData) { return AssetData.PackageName; }); InSection.AddSubMenu( ConcertAssetActionsSubMenuName, LOCTEXT("Concert_ContextMenu", "Multi-User Actions"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(PinThis.Get(), &FConcertWorkspaceUI::GenerateConcertAssetContextMenu, MoveTemp(TransformedAssets)), false, FSlateIcon(FConcertFrontendStyle::GetStyleSetName(), "Concert.MultiUser") ); }))
```

<a id="sym-137525"></a>

## FConcertWorkspaceUI::ExtendAssetContextMenuOptions::__anon7b7a7a4c0b02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 1012 · function

```
FConcertWorkspaceUI::ExtendAssetContextMenuOptions::__anon7b7a7a4c0b02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1012–1034

```
1011 Захват лямбды — [WeakThis = TWeakPtr<FConcertWorkspaceUI>(AsShared())]
1013 Объявляет — const TSharedPtr<FConcertWorkspaceUI> PinThis = WeakThis.Pin();
1014 Объявляет — UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>();
1015 Если (!Context || !Context->bCanBeModified || Context->SelectedAssets.Num() == 0 || !ensure(PinThis))
1017   Завершает вызов без значения
1020 Объявляет — TArray<FName> TransformedAssets;
1021 Вызывает Algo::Transform(Context->SelectedAssets, TransformedAssets, [](const FAssetData& AssetData) { return AssetData.PackageName; })
1026 Вызывает InSection.AddSubMenu( ConcertAssetActionsSubMenuName, LOCTEXT("Concert_ContextMenu", "Multi-User Actions"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(PinThis.Get(), &FConcertWorkspaceUI::GenerateConcertAssetContextMenu, MoveTemp(TransformedAssets)), false, FSlateIcon(FConcertFrontendStyle::GetStyleSetName(), "Concert.MultiUser") )
```

<a id="sym-137526"></a>

## FConcertWorkspaceUI::ExtendAssetContextMenuOptions::__anon7b7a7a4c0b02::__anon7b7a7a4c0c02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 1022 · function

```
FConcertWorkspaceUI::ExtendAssetContextMenuOptions::__anon7b7a7a4c0b02::__anon7b7a7a4c0c02(const FAssetData& AssetData)
```

Лямбда AST · строки 1022–1024

```
1021 Захват лямбды — []
1023 Возвращает AssetData.PackageName
```

<a id="sym-137527"></a>

## FConcertWorkspaceUI::GenerateConcertAssetContextMenu

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 1037 · function

```
void FConcertWorkspaceUI::GenerateConcertAssetContextMenu(FMenuBuilder & MenuBuilder,TArray<FName> AssetObjectPaths)
```

AST · строки 1037–1080

```
1039 Вызывает MenuBuilder.BeginSection("AssetConcertActions", LOCTEXT("AssetConcertActionsMenuHeading", "Multi-User"))
1043 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ConcertWVLock", "Lock Asset(s)"), LOCTEXT("ConcertWVLockTooltip", "Lock the asset(s) for editing."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FConcertWorkspaceUI::ExecuteLockResources, AssetObjectPaths), FCanExecuteAction::CreateSP(this, &FConcertWorkspaceUI::CanLockResources, AssetObjectPaths) ) )
1056 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ConcertWVUnlock", "Unlock Asset(s)"), LOCTEXT("ConcertWVUnlockTooltip", "Unlock the asset(s)."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FConcertWorkspaceUI::ExecuteUnlockResources, AssetObjectPaths), FCanExecuteAction::CreateSP(this, &FConcertWorkspaceUI::CanUnlockResources, AssetObjectPaths) ) )
1069 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ConcertWVHistory", "Asset history..."), LOCTEXT("ConcertWVHistoryToolTip", "View the asset's session history."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FConcertWorkspaceUI::ExecuteViewHistory, AssetObjectPaths) ) )
1079 Вызывает MenuBuilder.EndSection()
```

<a id="sym-137528"></a>

## FConcertWorkspaceUI::OnGenerateAssetViewLockStateIcons

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 1082 · function

```
TSharedRef<SWidget> FConcertWorkspaceUI::OnGenerateAssetViewLockStateIcons(const FAssetData & AssetData)
```

AST · строки 1082–1087

```
1084 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertWorkspaceUI)
1085 Возвращает SNew(SConcertWorkspaceLockStateIndicator, AsShared()) .AssetPath(AssetData.PackageName)
```

<a id="sym-137529"></a>

## FConcertWorkspaceUI::OnGenerateAssetViewLockStateTooltip

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 1089 · function

```
TSharedRef<SWidget> FConcertWorkspaceUI::OnGenerateAssetViewLockStateTooltip(const FAssetData & AssetData)
```

AST · строки 1089–1094

```
1091 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertWorkspaceUI)
1092 Возвращает SNew(SConcertWorkspaceLockStateTooltip, AsShared()) .AssetPath(AssetData.PackageName)
```

<a id="sym-137530"></a>

## FConcertWorkspaceUI::OnGenerateAssetViewModifiedByOtherIcon

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 1096 · function

```
TSharedRef<SWidget> FConcertWorkspaceUI::OnGenerateAssetViewModifiedByOtherIcon(const FAssetData & AssetData)
```

AST · строки 1096–1101

```
1098 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertWorkspaceUI)
1099 Возвращает SNew(SConcertWorkspaceModifiedByOtherIndicator, AsShared()) .AssetPath(AssetData.PackageName)
```

<a id="sym-137531"></a>

## FConcertWorkspaceUI::OnGenerateAssetViewModifiedByOtherTooltip

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 1103 · function

```
TSharedRef<SWidget> FConcertWorkspaceUI::OnGenerateAssetViewModifiedByOtherTooltip(const FAssetData & AssetData)
```

AST · строки 1103–1108

```
1105 Вызывает LLM_SCOPE_BYTAG(Concert_ConcertWorkspaceUI)
1106 Возвращает SNew(SConcertWorkspaceModifiedByOtherTooltip, AsShared()) .AssetPath(AssetData.PackageName)
```

<a id="sym-137532"></a>

## FConcertWorkspaceUI::OnPreSequencerInit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 1110 · function

```
void FConcertWorkspaceUI::OnPreSequencerInit(TSharedRef<ISequencer> InSequencer,TSharedRef<ISequencerObjectChangeListener> InObjectChangeListener,const FSequencerInitParams & InitParams)
```

AST · строки 1110–1142

```
1112 Если (InitParams.bEditWithinLevelEditor)
1114   Объявляет — TWeakPtr<FConcertWorkspaceUI> Weak = AsShared();
1115   Объявляет — TSharedPtr<FUICommandList> CommandList = MakeShared<FUICommandList>();
1117   Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
1118   Объявляет — TSharedPtr<FExtensibilityManager> ExtensionManager = SequencerModule.GetToolBarExtensibilityManager();
1120   Если (ToolbarExtender.IsValid())
1122     Вызывает ExtensionManager->RemoveExtender(ToolbarExtender)
1123     Вызывает ToolbarExtender.Reset()
1126   Записывает в ToolbarExtender значение MakeShareable(new FExtender)
1127   Вызывает ToolbarExtender->AddToolBarExtension( "CurveEditor", EExtensionHook::Before, CommandList, FToolBarExtensionDelegate::CreateLambda([Weak](FToolBarBuilder& ToolbarBuilder) { if (TSharedPtr<FConcertWorkspaceUI> PinThis = Weak.Pin()) { ToolbarBuilder.AddWidget(SNew(SConcertWorkspaceSequencerToolbarExtension, PinThis)); } }) )
1140   Вызывает ExtensionManager->AddExtender(ToolbarExtender)
```

<a id="sym-137533"></a>

## FConcertWorkspaceUI::OnPreSequencerInit::__anon7b7a7a4c0d02

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 1132 · function

```
FConcertWorkspaceUI::OnPreSequencerInit::__anon7b7a7a4c0d02(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 1132–1137

```
1131 Захват лямбды — [Weak]
1133 Если (TSharedPtr<FConcertWorkspaceUI> PinThis = Weak.Pin())
1135   Вызывает ToolbarBuilder.AddWidget(SNew(SConcertWorkspaceSequencerToolbarExtension, PinThis))
```

<a id="sym-137534"></a>

## FConcertWorkspaceUI::CreateHistoryTab

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.cpp, строка 1144 · function

```
TSharedRef<SDockTab> FConcertWorkspaceUI::CreateHistoryTab(const FName & ResourceName,const TSharedRef<IConcertSyncClient> & SyncClient)
```

AST · строки 1144–1188

```
1146 Объявляет — const TSharedRef<FClientSessionHistoryController> SessionHistoryController = MakeShared<FClientSessionHistoryController>(SyncClient, ResourceName);
1148 Возвращает SNew(SDockTab) .TabRole(ETabRole::DocumentTab) .ContentPadding(FMargin(3.0f)) .Label(FText::FromName(ResourceName)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(3.0f) .AutoWidth() [ SNew(SImage) // Todo: Find another icon for the history tab. .Image( FAppStyle::GetBrush( "LevelEditor.Tabs.Details" ) ) ] +SHorizontalBox::Slot() .Padding(3.0f) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("AssetsHistory", "{0}'s history."), FText::FromString(ResourceName.ToString()))) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] ] +SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(4.0f, 2.0f)) [ SNew(SSessionHistoryWrapper, SessionHistoryController) ] ] ]
```

<a id="sym-137535"></a>

## FConcertWorkspaceUI::FConcertWorkspaceUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 45 · prototype

```
FConcertWorkspaceUI::FConcertWorkspaceUI()
```

[Разбор связанной реализации](symbols-0138.md#sym-137500)

<a id="sym-137536"></a>

## FConcertWorkspaceUI::~FConcertWorkspaceUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 46 · prototype

```
FConcertWorkspaceUI::~FConcertWorkspaceUI()
```

[Разбор связанной реализации](symbols-0138.md#sym-137501)

<a id="sym-137537"></a>

## FConcertWorkspaceUI::InstallWorkspaceExtensions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 49 · prototype

```
void FConcertWorkspaceUI::InstallWorkspaceExtensions(TWeakPtr<IConcertClientWorkspace> InClientWorkspace,TWeakPtr<IConcertSyncClient> InSyncClient)
```

[Разбор связанной реализации](symbols-0138.md#sym-137502)

Комментарий исходника

```
Install UI extensions for the workspace UI.
```

<a id="sym-137538"></a>

## FConcertWorkspaceUI::UninstallWorspaceExtensions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 52 · prototype

```
void FConcertWorkspaceUI::UninstallWorspaceExtensions()
```

[Разбор связанной реализации](symbols-0138.md#sym-137503)

Комментарий исходника

```
Uninstall UI extensions for the workspace UI.
```

<a id="sym-137539"></a>

## FConcertWorkspaceUI::HasSessionChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 55 · prototype

```
bool FConcertWorkspaceUI::HasSessionChanges() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137505)

Комментарий исходника

```
Return true if the session contains changes yet to be persisted locally.
```

<a id="sym-137540"></a>

## FConcertWorkspaceUI::PromptPersistSessionChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 61 · prototype

```
bool FConcertWorkspaceUI::PromptPersistSessionChanges()
```

[Разбор связанной реализации](symbols-0138.md#sym-137507)

Комментарий исходника

```
Prompt User on which workspace file changes should be persisted and prepared for source control submission.
@return true if the user accepted to persist, false if it was canceled.
```

<a id="sym-137541"></a>

## FConcertWorkspaceUI::OnEndFrame

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 71 · prototype

```
void FConcertWorkspaceUI::OnEndFrame()
```

[Разбор связанной реализации](symbols-0138.md#sym-137520)

Комментарий исходника

```
On end frame callback.
```

<a id="sym-137542"></a>

## FConcertWorkspaceUI::SubmitChangelist

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 74 · prototype

```
bool FConcertWorkspaceUI::SubmitChangelist(const FConcertPersistCommand & PersistCommand,FText & OperationMessage)
```

[Разбор связанной реализации](symbols-0138.md#sym-137508)

Комментарий исходника

```
Check out and optionally submit files to source control.
```

<a id="sym-137543"></a>

## FConcertWorkspaceUI::GetUserDescriptionText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 77 · prototype

```
FText FConcertWorkspaceUI::GetUserDescriptionText(const FGuid & ClientId) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137509)

Комментарий исходника

```
Get a text description for the specified client that can be displayed in UI.
```

<a id="sym-137544"></a>

## FConcertWorkspaceUI::GetUserDescriptionText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 78 · prototype

```
FText FConcertWorkspaceUI::GetUserDescriptionText(const FConcertClientInfo & ClientInfo) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137510)

<a id="sym-137545"></a>

## FConcertWorkspaceUI::GetUserAvatarColor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 81 · prototype

```
FLinearColor FConcertWorkspaceUI::GetUserAvatarColor(const FGuid & ClientId) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137511)

Комментарий исходника

```
Returns the avatar color corresponding to the specified client Id (including this client).
```

<a id="sym-137546"></a>

## FConcertWorkspaceUI::GetWorkspaceLockId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 84 · prototype

```
FGuid FConcertWorkspaceUI::GetWorkspaceLockId() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137512)

Комментарий исходника

```
Get the local workspace's lock id.
```

<a id="sym-137547"></a>

## FConcertWorkspaceUI::GetResourceLockId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 87 · prototype

```
FGuid FConcertWorkspaceUI::GetResourceLockId(const FName InResourceName) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137513)

Комментарий исходника

```
Get the id of the client who owns the lock on a given resource.
```

<a id="sym-137548"></a>

## FConcertWorkspaceUI::CanLockResources

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 92 · prototype

```
bool FConcertWorkspaceUI::CanLockResources(TArray<FName> InResourceNames) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137514)

Комментарий исходника

```
@return whether a list of resources can be locked.
```

<a id="sym-137549"></a>

## FConcertWorkspaceUI::CanUnlockResources

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 97 · prototype

```
bool FConcertWorkspaceUI::CanUnlockResources(TArray<FName> InResourceNames) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137515)

Комментарий исходника

```
@return whether a list of resources can be unlocked.
```

<a id="sym-137550"></a>

## FConcertWorkspaceUI::ExecuteLockResources

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 100 · prototype

```
void FConcertWorkspaceUI::ExecuteLockResources(TArray<FName> InResourceNames)
```

[Разбор связанной реализации](symbols-0138.md#sym-137516)

Комментарий исходника

```
Lock a list of resources.
```

<a id="sym-137551"></a>

## FConcertWorkspaceUI::ExecuteUnlockResources

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 105 · prototype

```
void FConcertWorkspaceUI::ExecuteUnlockResources(TArray<FName> InResourceNames)
```

[Разбор связанной реализации](symbols-0138.md#sym-137517)

Комментарий исходника

```
Unlock a list of resources.
```

<a id="sym-137552"></a>

## FConcertWorkspaceUI::ExecuteViewHistory

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 110 · prototype

```
void FConcertWorkspaceUI::ExecuteViewHistory(TArray<FName> InResourceNames)
```

[Разбор связанной реализации](symbols-0138.md#sym-137518)

Комментарий исходника

```
View the history of the specified recourses.
```

<a id="sym-137553"></a>

## FConcertWorkspaceUI::IsAssetModifiedByOtherClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 119 · prototype

```
bool FConcertWorkspaceUI::IsAssetModifiedByOtherClients(const FName & AssetName,int32 * OutOtherClientsWithModifNum=nullptr,TArray<FConcertClientInfo> * OutOtherClientsWithModifInfo=nullptr,int32 OtherClientsWithModifMaxFetchNum=0) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137519)

Комментарий исходника

```
Returns true if the specified asset was modified by another user than the one associated to this workspace and optionally return the information about the last client who modified the resource.
@param[in] AssetName The name of the asset to look up.
@param[out] OutOtherClientsWithModifNum If not null, will contain how many other client(s) have modified the specified asset.
@param[out] OutOtherClientsWithModifInfo If not null, will contain the other client who modified the asset, up to OtherClientsWithModifMaxFetchNum.
@param[in] OtherClientsWithModifMaxFetchNum The maximum number of client info to store in OutOtherClientsWithModifInfo if the latter is not null.
```

<a id="sym-137554"></a>

## FConcertWorkspaceUI::OnMarkPackageDirty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 122 · prototype

```
void FConcertWorkspaceUI::OnMarkPackageDirty(UPackage * InPackage,bool bDirty)
```

[Разбор связанной реализации](symbols-0138.md#sym-137521)

Комментарий исходника

```
Delegate called when a package is marked dirty.
```

<a id="sym-137555"></a>

## FConcertWorkspaceUI::ExtendToolbarWithSourceControlMenu

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 125 · prototype

```
void FConcertWorkspaceUI::ExtendToolbarWithSourceControlMenu()
```

[Разбор связанной реализации](symbols-0138.md#sym-137522)

Комментарий исходника

```
Extends the toolbar with MU source control options
```

<a id="sym-137556"></a>

## FConcertWorkspaceUI::ExtendAssetContextMenuOptions

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 127 · prototype

```
void FConcertWorkspaceUI::ExtendAssetContextMenuOptions()
```

[Разбор связанной реализации](symbols-0138.md#sym-137524)

Комментарий исходника

```
Extends the content browser asset context menu with MU options.
```

<a id="sym-137557"></a>

## FConcertWorkspaceUI::GenerateConcertAssetContextMenu

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 129 · prototype

```
void FConcertWorkspaceUI::GenerateConcertAssetContextMenu(FMenuBuilder & MenuBuilder,TArray<FName> AssetObjectPaths)
```

[Разбор связанной реализации](symbols-0138.md#sym-137527)

Комментарий исходника

```
Called to generate concert asset context menu.
```

<a id="sym-137558"></a>

## FConcertWorkspaceUI::OnGenerateAssetViewLockStateIcons

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 132 · prototype

```
TSharedRef<SWidget> FConcertWorkspaceUI::OnGenerateAssetViewLockStateIcons(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0138.md#sym-137528)

Комментарий исходника

```
Delegate to generate an extra lock state indicator on content browser assets.
```

<a id="sym-137559"></a>

## FConcertWorkspaceUI::OnGenerateAssetViewLockStateTooltip

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 135 · prototype

```
TSharedRef<SWidget> FConcertWorkspaceUI::OnGenerateAssetViewLockStateTooltip(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0138.md#sym-137529)

Комментарий исходника

```
Delegate to generate extra lock state tooltip on content browser assets.
```

<a id="sym-137560"></a>

## FConcertWorkspaceUI::OnGenerateAssetViewModifiedByOtherIcon

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 138 · prototype

```
TSharedRef<SWidget> FConcertWorkspaceUI::OnGenerateAssetViewModifiedByOtherIcon(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0138.md#sym-137530)

Комментарий исходника

```
Delegate to generate an extra "modified by other" icon on content browser assets.
```

<a id="sym-137561"></a>

## FConcertWorkspaceUI::OnGenerateAssetViewModifiedByOtherTooltip

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 141 · prototype

```
TSharedRef<SWidget> FConcertWorkspaceUI::OnGenerateAssetViewModifiedByOtherTooltip(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0138.md#sym-137531)

Комментарий исходника

```
Delegate to generate the "modified by..." tooltip  on content browser assets.
```

<a id="sym-137562"></a>

## FConcertWorkspaceUI::OnPreSequencerInit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 149 · prototype

```
void FConcertWorkspaceUI::OnPreSequencerInit(TSharedRef<ISequencer> InSequencer,TSharedRef<ISequencerObjectChangeListener> InObjectChangeListener,const FSequencerInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0138.md#sym-137532)

Комментарий исходника

```
Handle the initialization hooks for a new sequencer instance

@param InSequencer	The sequencer that has just been created. Should not hold persistent shared references.
@param InitParams	The initialization parameters the sequencer is going to be initialized with.
```

<a id="sym-137563"></a>

## FConcertWorkspaceUI::CreateHistoryTab

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/ConcertWorkspaceUI.h, строка 152 · prototype

```
TSharedRef<SDockTab> FConcertWorkspaceUI::CreateHistoryTab(const FName & ResourceName,const TSharedRef<IConcertSyncClient> & SyncClient)
```

[Разбор связанной реализации](symbols-0138.md#sym-137534)

Комментарий исходника

```
Create an asset history tab filtered with a resource name.
```

<a id="sym-137564"></a>

## UE::MultiUserClient::FGameVisibilityColumnToggler::FGameVisibilityColumnToggler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Misc/GameVisibilityColumnToggler.cpp, строка 16 · function

```
UE::MultiUserClient::FGameVisibilityColumnToggler::FGameVisibilityColumnToggler(TSharedRef<IConcertSyncClient> InMultiUserClient)
```

AST · строки 16–21

```
17 Инициализирует — : MultiUserClient(InMultiUserClient)
19 Вызывает MultiUserClient->OnSyncSessionStartup().AddRaw(this, &FGameVisibilityColumnToggler::OnStartSession)
20 Вызывает MultiUserClient->OnSyncSessionShutdown().AddRaw(this, &FGameVisibilityColumnToggler::OnStopSession)
```

<a id="sym-137565"></a>

## UE::MultiUserClient::FGameVisibilityColumnToggler::~FGameVisibilityColumnToggler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Misc/GameVisibilityColumnToggler.cpp, строка 23 · function

```
UE::MultiUserClient::FGameVisibilityColumnToggler::~FGameVisibilityColumnToggler()
```

AST · строки 23–27

```
25 Вызывает MultiUserClient->OnSyncSessionStartup().RemoveAll(this)
26 Вызывает MultiUserClient->OnSyncSessionShutdown().RemoveAll(this)
```

<a id="sym-137566"></a>

## UE::MultiUserClient::FGameVisibilityColumnToggler::OnStartSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Misc/GameVisibilityColumnToggler.cpp, строка 29 · function

```
void UE::MultiUserClient::FGameVisibilityColumnToggler::OnStartSession(const IConcertSyncClient *)
```

AST · строки 29–38

```
31 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
32 Объявляет — const TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
33 Если (const TSharedPtr<WorldHierarchy::IWorldHierarchy> LevelsTab = LevelEditor->GetWorldHierarchy().Pin())
35   Записывает в bHideVisibilityColumnOnSessionLeave значение !LevelsTab->IsColumnVisible(WorldHierarchy::HierarchyColumns::ColumnID_GameVisibility)
36   Вызывает LevelsTab->SetColumnVisible(WorldHierarchy::HierarchyColumns::ColumnID_GameVisibility, true)
```

<a id="sym-137567"></a>

## UE::MultiUserClient::FGameVisibilityColumnToggler::OnStopSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Misc/GameVisibilityColumnToggler.cpp, строка 40 · function

```
void UE::MultiUserClient::FGameVisibilityColumnToggler::OnStopSession(const IConcertSyncClient *)
```

AST · строки 40–52

```
42 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
43 Объявляет — const TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
44 Если (LevelEditor.IsValid())
46   Если (const TSharedPtr<WorldHierarchy::IWorldHierarchy> LevelsTab = LevelEditor->GetWorldHierarchy().Pin(); LevelsTab && bHideVisibilityColumnOnSessionLeave)
49     Вызывает LevelsTab->SetColumnVisible(WorldHierarchy::HierarchyColumns::ColumnID_GameVisibility, false)
```

<a id="sym-137568"></a>

## UE::MultiUserClient::FGameVisibilityColumnToggler::FGameVisibilityColumnToggler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Misc/GameVisibilityColumnToggler.h, строка 24 · prototype

```
UE::MultiUserClient::FGameVisibilityColumnToggler::FGameVisibilityColumnToggler(TSharedRef<IConcertSyncClient> InMultiUserClient)
```

[Разбор связанной реализации](symbols-0138.md#sym-137564)

<a id="sym-137569"></a>

## UE::MultiUserClient::FGameVisibilityColumnToggler::~FGameVisibilityColumnToggler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Misc/GameVisibilityColumnToggler.h, строка 25 · prototype

```
UE::MultiUserClient::FGameVisibilityColumnToggler::~FGameVisibilityColumnToggler()
```

[Разбор связанной реализации](symbols-0138.md#sym-137565)

<a id="sym-137570"></a>

## UE::MultiUserClient::FGameVisibilityColumnToggler::OnStartSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Misc/GameVisibilityColumnToggler.h, строка 35 · prototype

```
void UE::MultiUserClient::FGameVisibilityColumnToggler::OnStartSession(const IConcertSyncClient * Client)
```

[Разбор связанной реализации](symbols-0138.md#sym-137566)

<a id="sym-137571"></a>

## UE::MultiUserClient::FGameVisibilityColumnToggler::OnStopSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Misc/GameVisibilityColumnToggler.h, строка 36 · prototype

```
void UE::MultiUserClient::FGameVisibilityColumnToggler::OnStopSession(const IConcertSyncClient * Client)
```

[Разбор связанной реализации](symbols-0138.md#sym-137567)

<a id="sym-137572"></a>

## LLM_DEFINE_TAG

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 90 · prototype

```
LLM_DEFINE_TAG(Concert_MultiUserClient)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-137573"></a>

## MultiUserClientUtil::KillProcess

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 95 · function

```
void MultiUserClientUtil::KillProcess(uint32 ProcessID)
```

AST · строки 95–106

```
97 Ветка препроцессора — #if PLATFORM_MAC || PLATFORM_LINUX
100   Вызывает ::kill(static_cast<pid_t>(ProcessID), SIGTERM)
101   Ветка препроцессора — #else
102     Объявляет — FProcHandle ProcHandle = FPlatformProcess::OpenProcess(ProcessID);
103     Вызывает FPlatformProcess::TerminateProc(ProcHandle)
104     Вызывает FPlatformProcess::CloseProc(ProcHandle)
```

<a id="sym-137574"></a>

## FConcertClientConnectionValidationTask::FConcertClientConnectionValidationTask

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 122 · function

```
FConcertClientConnectionValidationTask::FConcertClientConnectionValidationTask(const UConcertClientConfig * InClientConfig)
```

AST · строки 122–125

```
123 Инициализирует — : ClientConfig(InClientConfig) , SharedState(MakeShared<FSharedAsyncState, ESPMode::ThreadSafe>())
125 Пустое тело функции.
```

<a id="sym-137575"></a>

## FConcertClientConnectionValidationTask::Abort

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 127 · function

```
void FConcertClientConnectionValidationTask::Abort()
```

AST · строки 127–131

```
129 Вызывает Cancel()
130 Вызывает SharedState.Reset()
```

<a id="sym-137576"></a>

## FConcertClientConnectionValidationTask::Tick

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 133 · function

```
void FConcertClientConnectionValidationTask::Tick(EConcertConnectionTaskAction TaskAction)
```

AST · строки 133–151

```
136 Если (GetStatus() == EConcertResponseCode::InvalidRequest)
138   Если (TaskAction == EConcertConnectionTaskAction::Continue)
140     Записывает в SharedState->Result значение EConcertResponseCode::Success
142   Иначе
142     Если (TaskAction == EConcertConnectionTaskAction::Cancel)
144       Записывает в SharedState->Result значение EConcertResponseCode::Failed
147 Иначе
147   Если (TaskAction == EConcertConnectionTaskAction::Cancel)
149     Вызывает Cancel()
```

<a id="sym-137577"></a>

## FConcertClientConnectionValidationTask::CanCancel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 153 · function

```
bool FConcertClientConnectionValidationTask::CanCancel() const
```

Возвращает результат SharedState.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–158

```
157 Возвращает SharedState.IsValid()
```

<a id="sym-137578"></a>

## FConcertClientConnectionValidationTask::GetStatus

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 160 · function

```
EConcertResponseCode FConcertClientConnectionValidationTask::GetStatus() const
```

Выбирает возвращаемое выражение по условию SharedState. При истинном условии вычисляется SharedState->Result, при ложном — EConcertResponseCode::Failed.

AST · строки 160–163

```
162 Возвращает SharedState ? SharedState->Result : EConcertResponseCode::Failed
```

<a id="sym-137579"></a>

## FConcertClientConnectionValidationTask::GetPrompt

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 165 · function

```
FText FConcertClientConnectionValidationTask::GetPrompt() const
```

AST · строки 165–168

```
167 Возвращает SharedState ? SharedState->PromptText : FText::GetEmpty()
```

<a id="sym-137580"></a>

## FConcertClientConnectionValidationTask::GetError

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 170 · function

```
FConcertConnectionError FConcertClientConnectionValidationTask::GetError() const
```

AST · строки 170–173

```
172 Возвращает SharedState ? SharedState->Error : FConcertConnectionError{ MultiUserClientUtil::GenericWorkspaceValidationErrorCode , LOCTEXT("ValidatingWorkspace_Aborted", "The workspace validation request was aborted.") }
```

<a id="sym-137581"></a>

## FConcertClientConnectionValidationTask::GetErrorDelegate

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 175 · function

```
FSimpleDelegate FConcertClientConnectionValidationTask::GetErrorDelegate() const
```

AST · строки 175–181

```
177 Возвращает FSimpleDelegate::CreateLambda([]() { FMessageLog("Concert").Open(); })
```

<a id="sym-137582"></a>

## FConcertClientConnectionValidationTask::GetErrorDelegate::__anon63ed13200102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 178 · function

```
FConcertClientConnectionValidationTask::GetErrorDelegate::__anon63ed13200102()
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — []
179 Вызывает FMessageLog("Concert").Open()
```

<a id="sym-137583"></a>

## FConcertClientConnectionValidationTask::GetDescription

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 183 · function

```
FText FConcertClientConnectionValidationTask::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ValidatingWorkspace", "Validating Workspace...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает LOCTEXT("ValidatingWorkspace", "Validating Workspace...")
```

<a id="sym-137584"></a>

## FConcertClientConnectionValidationTask::GetValidationModeResultOnFailure

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 197 · function

```
EConcertResponseCode FConcertClientConnectionValidationTask::GetValidationModeResultOnFailure(const UConcertClientConfig * InClientConfig,bool bDoNotUseSoftAuto=false)
```

AST · строки 197–214

```
199 Выбор ветви — switch (InClientConfig->SourceControlSettings.ValidationMode)
201   Ветка EConcertSourceValidationMode::Hard
202     Возвращает EConcertResponseCode::Failed
203   Ветка EConcertSourceValidationMode::Soft
205     Возвращает EConcertResponseCode::InvalidRequest
206   Ветка EConcertSourceValidationMode::SoftAutoProceed
207     Если (bDoNotUseSoftAuto)
209       Возвращает EConcertResponseCode::InvalidRequest
211     Возвращает EConcertResponseCode::Success
213 Возвращает EConcertResponseCode::Failed
```

<a id="sym-137585"></a>

## FConcertClientConnectionValidationTask::Cancel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 216 · function

```
void FConcertClientConnectionValidationTask::Cancel()
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-137586"></a>

## FConcertClientConnectionSourceControlValidationTask::FConcertClientConnectionSourceControlValidationTask

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 228 · function

```
FConcertClientConnectionSourceControlValidationTask::FConcertClientConnectionSourceControlValidationTask(const UConcertClientConfig * InClientConfig)
```

AST · строки 228–230

```
229 Инициализирует — : FConcertClientConnectionValidationTask(InClientConfig)
230 Пустое тело функции.
```

<a id="sym-137587"></a>

## FConcertClientConnectionSourceControlValidationTask::Execute

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 232 · function

```
void FConcertClientConnectionSourceControlValidationTask::Execute()
```

AST · строки 232–259

```
235 Вызывает check(SharedState && SharedState->Result == EConcertResponseCode::Pending)
236 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
237 Объявляет — ISourceControlProvider& SourceControlProvider = SourceControlModule.GetProvider();
240 Если (SourceControlModule.IsEnabled() && SourceControlProvider.IsAvailable())
243   Объявляет — TArray<FString> RootPaths;
244   Вызывает FPackageName::QueryRootContentPaths(RootPaths)
245   Перебор — for (const FString& RootPath : RootPaths)
247     Объявляет — const FString RootPathOnDisk = FPackageName::LongPackageNameToFilename(RootPath);
248     Вызывает SharedState->ContentPaths.Add(FPaths::ConvertRelativePathToFull(RootPathOnDisk))
251   Записывает в UpdateStatusOperation значение ISourceControlOperation::Create<FUpdateStatus>()
252   Вызывает UpdateStatusOperation->SetUpdateModifiedState(true)
253   Вызывает SourceControlProvider.Execute(UpdateStatusOperation.ToSharedRef(), SharedState->ContentPaths, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateStatic(&FConcertClientConnectionSourceControlValidationTask::HandleAsyncResult, SharedState.ToSharedRef(), ClientConfig))
255 Иначе
257   Записывает в SharedState->Result значение EConcertResponseCode::Success
```

<a id="sym-137588"></a>

## FConcertClientConnectionSourceControlValidationTask::Cancel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 262 · function

```
void FConcertClientConnectionSourceControlValidationTask::Cancel()
```

AST · строки 262–283

```
264 Если (SharedState && UpdateStatusOperation)
266   Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
267   Объявляет — ISourceControlProvider& SourceControlProvider = SourceControlModule.GetProvider();
268   Если (ensure(SourceControlModule.IsEnabled() && SourceControlProvider.IsAvailable()))
272     Если (SourceControlProvider.CanCancelOperation(UpdateStatusOperation.ToSharedRef()))
274       Вызывает SourceControlProvider.CancelOperation(UpdateStatusOperation.ToSharedRef())
276     Иначе
278       Вызывает SharedState.Reset()
281   Вызывает UpdateStatusOperation.Reset()
```

<a id="sym-137589"></a>

## FConcertClientConnectionSourceControlValidationTask::HandleAsyncResult

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 286 · function

```
void FConcertClientConnectionSourceControlValidationTask::HandleAsyncResult(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult,TSharedRef<FSharedAsyncState,ESPMode::ThreadSafe> InSharedState,const UConcertClientConfig * InClientConfig)
```

AST · строки 286–339

```
288 Выбор ветви — switch (InResult)
290   Ветка ECommandResult::Succeeded
292     Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
293     Объявляет — ISourceControlProvider& SourceControlProvider = SourceControlModule.GetProvider();
294     Если (ensure(SourceControlProvider.IsEnabled() && SourceControlProvider.IsAvailable()))
296       Объявляет — FMessageLog MessageLog("Concert");
297       Объявляет — TArray<FSourceControlStateRef> ModifiedStates = SourceControlProvider.GetCachedStateByPredicate([](const FSourceControlStateRef& StateRef) { return ((StateRef->IsAdded() || StateRef->IsDeleted() || StateRef->IsModified()) && FPackageName::IsPackageFilename(StateRef->GetFilename())); });
304       Перебор — for (const FSourceControlStateRef& StateRef : ModifiedStates)
306         Вызывает MessageLog.Warning(FText::Format(LOCTEXT("ValidatingWorkspace_LocalChanges_Log", "Workspace validation failed: '{0}' contains local changes before joining a multi-user session."), FText::FromString(StateRef->GetFilename())))
309       Если (ModifiedStates.Num() > 0)
311         Записывает в InSharedState->Result значение GetValidationModeResultOnFailure(InClientConfig)
312         Записывает в InSharedState->PromptText значение LOCTEXT("ValidatingWorkspace_SCContinue", "Continue")
313         Записывает в InSharedState->Error.ErrorCode значение MultiUserClientUtil::SourceControlValidationErrorCode
314         Записывает в InSharedState->Error.ErrorText значение InClientConfig->SourceControlSettings.ValidationMode == EConcertSourceValidationMode::Hard ? LOCTEXT("ValidatingWorkspace_LocalChangesHard", "This workspace has local changes. Please submit or revert these changes before attempting to connect.") : LOCTEXT("ValidatingWorkspace_LocalChangesSoft", "This workspace has local changes. Local changes won't be immediately available to other users.")
318       Иначе
320         Записывает в InSharedState->Result значение EConcertResponseCode::Success
324     Выходит из ближайшего цикла или switch — break;
325   Ветка ECommandResult::Cancelled
326     Записывает в InSharedState->Result значение EConcertResponseCode::Failed
327     Записывает в InSharedState->Error.ErrorCode значение MultiUserClientUtil::SourceControlValidationCancelErrorCode
328     Записывает в InSharedState->Error.ErrorText значение LOCTEXT("ValidatingWorkspace_Canceled", "The workspace validation request was canceled.")
329     Выходит из ближайшего цикла или switch — break;
330   Ветка default
331     Записывает в InSharedState->Result значение GetValidationModeResultOnFailure(InClientConfig, true)
332     Записывает в InSharedState->PromptText значение LOCTEXT("ValidatingWorkspace_SCContinue", "Continue")
333     Записывает в InSharedState->Error.ErrorCode значение MultiUserClientUtil::SourceControlValidationGenericErrorCode
334     Записывает в InSharedState->Error.ErrorText значение InClientConfig->SourceControlSettings.ValidationMode == EConcertSourceValidationMode::Hard ? LOCTEXT("ValidatingWorkspace_Failed", "The workspace validation request failed. Please check your revision control settings.") : LOCTEXT("ValidatingWorkspace_FailedSoft", "This workspace validation request failed. Please check your revision control settings. Local changes will not available to other users.")
337     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-137590"></a>

## FConcertClientConnectionSourceControlValidationTask::HandleAsyncResult::__anon63ed13200202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 298 · function

```
FConcertClientConnectionSourceControlValidationTask::HandleAsyncResult::__anon63ed13200202(const FSourceControlStateRef& StateRef)
```

Лямбда AST · строки 298–301

```
297 Захват лямбды — []
299 Возвращает ((StateRef->IsAdded() || StateRef->IsDeleted() || StateRef->IsModified()) && FPackageName::IsPackageFilename(StateRef->GetFilename()))
```

<a id="sym-137591"></a>

## FConcertClientConnectionDirtyPackagesValidationTask::FConcertClientConnectionDirtyPackagesValidationTask

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 350 · function

```
FConcertClientConnectionDirtyPackagesValidationTask::FConcertClientConnectionDirtyPackagesValidationTask(const UConcertClientConfig * InClientConfig)
```

AST · строки 350–352

```
351 Инициализирует — : FConcertClientConnectionValidationTask(InClientConfig)
352 Пустое тело функции.
```

<a id="sym-137592"></a>

## FConcertClientConnectionDirtyPackagesValidationTask::Execute

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 354 · function

```
void FConcertClientConnectionDirtyPackagesValidationTask::Execute()
```

AST · строки 354–386

```
356 Объявляет — TArray<UPackage*> DirtyPackages;
357 Ветка препроцессора — #if WITH_EDITOR
359   Объявляет — FScopedSlowTask SlowTask(1.0f, LOCTEXT("ValidatingWorkspace_DirtyPackagesTask", "Checking for Dirty Packages..."));
360   Вызывает SlowTask.MakeDialog()
362   Вызывает UEditorLoadingAndSavingUtils::GetDirtyMapPackages(DirtyPackages)
363   Вызывает UEditorLoadingAndSavingUtils::GetDirtyContentPackages(DirtyPackages)
366 Если (DirtyPackages.Num() > 0)
369   Объявляет — FMessageLog MessageLog("Concert");
370   Перебор — for (UPackage* Package : DirtyPackages)
372     Вызывает MessageLog.Warning(FText::Format(LOCTEXT("ValidatingWorkspace_InMemoryChanges_Log", "Workspace validation failed: '{0}' contains in-memory changes before joining a multi-user session."), FText::FromName(Package->GetFName())))
375   Записывает в SharedState->Result значение GetValidationModeResultOnFailure(ClientConfig)
376   Записывает в SharedState->PromptText значение LOCTEXT("ValidatingWorkspace_DiscardChanges", "Discard")
377   Записывает в SharedState->Error.ErrorCode значение MultiUserClientUtil::DirtyPackageValidationErrorCode
378   Записывает в SharedState->Error.ErrorText значение SharedState->Result == EConcertResponseCode::Failed ? LOCTEXT("ValidatingWorkspace_InMemoryChanges_Fail", "This workspace has in-memory changes. Connection aborted.") : LOCTEXT("ValidatingWorkspace_InMemoryChanges_Prompt", "This workspace has in-memory changes. Continue will discard changes.")
382 Иначе
384   Записывает в SharedState->Result значение EConcertResponseCode::Success
```

<a id="sym-137593"></a>

## FMultiUserSettingsDetails::MakeInstance

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 396 · function

```
TSharedRef<IDetailCustomization> FMultiUserSettingsDetails::MakeInstance()
```

AST · строки 396–399

```
398 Возвращает MakeShared<FMultiUserSettingsDetails>()
```

<a id="sym-137594"></a>

## FMultiUserSettingsDetails::CustomizeDetails

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 402 · function

```
void FMultiUserSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 402–451

```
404 Объявляет — IDetailCategoryBuilder& ClientSettingsCategory = InDetailLayout.EditCategory(TEXT("Client Settings"), FText::GetEmpty(), ECategoryPriority::Important);
406 Записывает в DisplayNameHandle значение InDetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UConcertClientConfig, ClientSettings.DisplayName))
407 Объявляет — FString DisplayNamePropertyPath = DisplayNameHandle->GeneratePathToProperty();
409 Записывает в DefaultSessionNameHandle значение InDetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UConcertClientConfig, DefaultSessionName))
410 Объявляет — FString DefaultSessionNamePropertyPath = DefaultSessionNameHandle->GeneratePathToProperty();
412 Записывает в DefaultSessionToRestoreHandle значение InDetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UConcertClientConfig, DefaultSessionToRestore))
413 Объявляет — FString DefaultSessionToRestorePropertyPath = DefaultSessionToRestoreHandle->GeneratePathToProperty();
415 Записывает в DefaultSaveSessionAsHandle значение InDetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UConcertClientConfig, DefaultSaveSessionAs))
416 Объявляет — FString DefaultSaveSessionAsPropertyPath = DefaultSaveSessionAsHandle->GeneratePathToProperty();
419 Объявляет — TArray<TSharedRef<IPropertyHandle>> DefaultProperties;
420 Вызывает ClientSettingsCategory.GetDefaultProperties(DefaultProperties)
421 Перебор — for (TSharedRef<IPropertyHandle>& PropertyHandle : DefaultProperties)
423   Вызывает PropertyHandle->MarkHiddenByCustomization()
424   Объявляет — FString PropertyPath = PropertyHandle->GeneratePathToProperty();
426   Если (DisplayNamePropertyPath == PropertyPath)
428     Вызывает CustomizeEditableTextBox(ClientSettingsCategory, DisplayNameHandle, FText::FromString(GetDefault<UConcertClientConfig>()->ClientSettings.DisplayName), FOnTextChanged::CreateSP(this, &FMultiUserSettingsDetails::OnDisplayNameChanged), FOnTextCommitted::CreateSP(this, &FMultiUserSettingsDetails::OnDisplayNameCommitted), DisplayNameText)
431   Иначе
431     Если (DefaultSessionNamePropertyPath == PropertyPath)
433       Вызывает CustomizeEditableTextBox(ClientSettingsCategory, DefaultSessionNameHandle, FText::FromString(GetDefault<UConcertClientConfig>()->DefaultSessionName), FOnTextChanged::CreateSP(this, &FMultiUserSettingsDetails::OnDefaultSessionNameChanged), FOnTextCommitted::CreateSP(this, &FMultiUserSettingsDetails::OnDefaultSessionNameCommitted), DefaultSessionNameText)
436     Иначе
436       Если (DefaultSessionToRestorePropertyPath == PropertyPath)
438         Вызывает CustomizeEditableTextBox(ClientSettingsCategory, DefaultSessionToRestoreHandle, FText::FromString(GetDefault<UConcertClientConfig>()->DefaultSessionToRestore), FOnTextChanged::CreateSP(this, &FMultiUserSettingsDetails::OnDefaultSessionToRestoreChanged), FOnTextCommitted::CreateSP(this, &FMultiUserSettingsDetails::OnDefaultSessionToRestoreCommitted), DefaultSessionToRestoreText)
441       Иначе
441         Если (DefaultSaveSessionAsPropertyPath == PropertyPath)
443           Вызывает CustomizeEditableTextBox(ClientSettingsCategory, DefaultSaveSessionAsHandle, FText::FromString(GetDefault<UConcertClientConfig>()->DefaultSaveSessionAs), FOnTextChanged::CreateSP(this, &FMultiUserSettingsDetails::OnDefaultSaveSessionAsChanged), FOnTextCommitted::CreateSP(this, &FMultiUserSettingsDetails::OnDefaultSaveSessionAsCommitted), DefaultSaveSessionAsText)
446         Иначе
448           Вызывает ClientSettingsCategory.AddProperty(PropertyHandle)
```

<a id="sym-137595"></a>

## FMultiUserSettingsDetails::CustomizeEditableTextBox

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 453 · function

```
void FMultiUserSettingsDetails::CustomizeEditableTextBox(IDetailCategoryBuilder & CategoryBuilder,TSharedPtr<IPropertyHandle> PropertyHandle,FText InitialValue,const FOnTextChanged & OnTextChanged,const FOnTextCommitted & OnTextCommitted,TSharedPtr<SEditableTextBox> & OutTextBox)
```

AST · строки 453–475

```
455 Операция — CategoryBuilder.AddCustomRow(PropertyHandle->GetPropertyDisplayName()) .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SBox) .Padding(FMargin(0, 1, 0, 1)) // To ensure the text has same size as the default one. [ SAssignNew(OutTextBox, SEditableTextBox) .Font(FAppStyle::GetFontStyle((TEXT("PropertyWindow.NormalFont")))) .Text(InitialValue) .SelectAllTextWhenFocused(true) .SelectAllTextOnCommit(true) .ClearKeyboardFocusOnCommit(false) .OnTextChanged(OnTextChanged) .OnTextCommitted(OnTextCommitted) ] ]
```

<a id="sym-137596"></a>

## FMultiUserSettingsDetails::OnDisplayNameChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 477 · function

```
void FMultiUserSettingsDetails::OnDisplayNameChanged(const FText & Value)
```

AST · строки 477–480

```
479 Вызывает DisplayNameText->SetError(ConcertSettingsUtils::ValidateDisplayName(Value.ToString()))
```

<a id="sym-137597"></a>

## FMultiUserSettingsDetails::OnDisplayNameCommitted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 482 · function

```
void FMultiUserSettingsDetails::OnDisplayNameCommitted(const FText & NewText,ETextCommit::Type)
```

AST · строки 482–489

```
484 Объявляет — FString DisplayName = NewText.ToString();
485 Если (ConcertSettingsUtils::ValidateDisplayName(DisplayName).IsEmpty())
487   Вызывает DisplayNameHandle->SetValueFromFormattedString(DisplayName)
```

<a id="sym-137598"></a>

## FMultiUserSettingsDetails::OnDefaultSessionNameChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 491 · function

```
void FMultiUserSettingsDetails::OnDefaultSessionNameChanged(const FText & NewText)
```

Передаёт управление OnSessionNameChanged с аргументами NewText, DefaultSessionNameText. Сам вызов записан как отдельная инструкция.

AST · строки 491–494

```
493 Вызывает OnSessionNameChanged(NewText, DefaultSessionNameText)
```

<a id="sym-137599"></a>

## FMultiUserSettingsDetails::OnDefaultSessionNameCommitted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 496 · function

```
void FMultiUserSettingsDetails::OnDefaultSessionNameCommitted(const FText & NewText,ETextCommit::Type)
```

Передаёт управление OnSessionNameCommitted с аргументами NewText, DefaultSessionNameHandle. Сам вызов записан как отдельная инструкция.

AST · строки 496–499

```
498 Вызывает OnSessionNameCommitted(NewText, DefaultSessionNameHandle)
```

<a id="sym-137600"></a>

## FMultiUserSettingsDetails::OnDefaultSessionToRestoreChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 501 · function

```
void FMultiUserSettingsDetails::OnDefaultSessionToRestoreChanged(const FText & NewText)
```

Передаёт управление OnSessionNameChanged с аргументами NewText, DefaultSessionToRestoreText. Сам вызов записан как отдельная инструкция.

AST · строки 501–504

```
503 Вызывает OnSessionNameChanged(NewText, DefaultSessionToRestoreText)
```

<a id="sym-137601"></a>

## FMultiUserSettingsDetails::OnDefaultSessionToRestoreCommitted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 506 · function

```
void FMultiUserSettingsDetails::OnDefaultSessionToRestoreCommitted(const FText & NewText,ETextCommit::Type)
```

Передаёт управление OnSessionNameCommitted с аргументами NewText, DefaultSessionToRestoreHandle. Сам вызов записан как отдельная инструкция.

AST · строки 506–509

```
508 Вызывает OnSessionNameCommitted(NewText, DefaultSessionToRestoreHandle)
```

<a id="sym-137602"></a>

## FMultiUserSettingsDetails::OnDefaultSaveSessionAsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 511 · function

```
void FMultiUserSettingsDetails::OnDefaultSaveSessionAsChanged(const FText & NewText)
```

Передаёт управление OnSessionNameChanged с аргументами NewText, DefaultSaveSessionAsText. Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает OnSessionNameChanged(NewText, DefaultSaveSessionAsText)
```

<a id="sym-137603"></a>

## FMultiUserSettingsDetails::OnDefaultSaveSessionAsCommitted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 516 · function

```
void FMultiUserSettingsDetails::OnDefaultSaveSessionAsCommitted(const FText & NewText,ETextCommit::Type)
```

Передаёт управление OnSessionNameCommitted с аргументами NewText, DefaultSaveSessionAsHandle. Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает OnSessionNameCommitted(NewText, DefaultSaveSessionAsHandle)
```

<a id="sym-137604"></a>

## FMultiUserSettingsDetails::OnSessionNameChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 521 · function

```
void FMultiUserSettingsDetails::OnSessionNameChanged(const FText & Value,TSharedPtr<SEditableTextBox> TextBox)
```

AST · строки 521–532

```
523 Объявляет — FString SessionName = Value.ToString();
524 Если (SessionName.IsEmpty())
526   Вызывает TextBox->SetError(FText::GetEmpty())
528 Иначе
530   Вызывает TextBox->SetError(ConcertSettingsUtils::ValidateSessionName(SessionName))
```

<a id="sym-137605"></a>

## FMultiUserSettingsDetails::OnSessionNameCommitted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 534 · function

```
void FMultiUserSettingsDetails::OnSessionNameCommitted(const FText & NewText,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 534–542

```
537 Объявляет — FString SessionName = NewText.ToString();
538 Если (SessionName.IsEmpty() || ConcertSettingsUtils::ValidateSessionName(SessionName).IsEmpty())
540   Вызывает PropertyHandle->SetValueFromFormattedString(NewText.ToString())
```

<a id="sym-137606"></a>

## FConcertUICommands::FConcertUICommands

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 565 · function

```
FConcertUICommands::FConcertUICommands()
```

AST · строки 565–567

```
566 Инициализирует — : TCommands<FConcertUICommands>("Concert", LOCTEXT("ConcertCommands", "Multi-User"), NAME_None, FConcertFrontendStyle::GetStyleSetName())
567 Пустое тело функции.
```

<a id="sym-137607"></a>

## FConcertUICommands::RegisterCommands

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 569 · function

```
void FConcertUICommands::RegisterCommands()
```

AST · строки 569–575

```
571 Вызывает UI_COMMAND(TriggerToolbarButtonCmd, "Browse/Join/Leave", "Browse/Join/Leave Multi-User sessions depending on current state", EUserInterfaceActionType::Button, FInputChord())
572 Вызывает UI_COMMAND(OpenBrowser, "Session Browser...", "Open the Multi-User session browser", EUserInterfaceActionType::Button, FInputChord())
573 Вызывает UI_COMMAND(OpenSettings, "Multi-User Settings...", "Open the Multi-User settings", EUserInterfaceActionType::Button, FInputChord())
574 Вызывает UI_COMMAND(LaunchServer, "Launch Multi-User Server", "Launch a local Multi-User server", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-137608"></a>

## GenerateConcertMenuContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 583 · function

```
TSharedRef<SWidget> GenerateConcertMenuContent(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 583–596

```
585 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
586 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
588 Вызывает MenuBuilder.BeginSection("Concert", LOCTEXT("ConcertToolbarMenu", "Multi-User Menu"))
590 Вызывает MenuBuilder.AddMenuEntry(FConcertUICommands::Get().OpenBrowser)
591 Вызывает MenuBuilder.AddMenuEntry(FConcertUICommands::Get().OpenSettings)
592 Вызывает MenuBuilder.AddMenuEntry(FConcertUICommands::Get().LaunchServer)
594 Вызывает MenuBuilder.EndSection()
595 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-137609"></a>

## FMultiUserClientModule::StartupModule

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 603 · function

```
void FMultiUserClientModule::StartupModule()
```

AST · строки 603–647

```
605 Вызывает LLM_SCOPE_BYTAG(Concert_MultiUserClient)
608 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FMultiUserClientModule::HandleAppPreExit)
611 Записывает в MultiUserClient значение IConcertSyncClientModule::Get().CreateClient(TEXT("MultiUser"))
612 Вызывает MultiUserClient->GetConcertClient()->OnGetPreConnectionTasks().AddRaw(this, &FMultiUserClientModule::GetPreConnectionTasks)
615 Объявляет — UConcertClientConfig* ClientConfig = IConcertSyncClientModule::Get().ParseClientSettings(FCommandLine::Get());
618 Записывает в bHasRequiredCommunicationPluginEnabled значение MultiUserClientUtils::HasServerCompatibleCommunicationPluginEnabled()
619 Если (!bHasRequiredCommunicationPluginEnabled)
621   Записывает в ClientConfig->bAutoConnect значение false
625 Вызывает MultiUserClient->OnWorkspaceStartup().AddRaw(this, &FMultiUserClientModule::OnWorkspaceStartup)
626 Вызывает MultiUserClient->OnWorkspaceShutdown().AddRaw(this, &FMultiUserClientModule::OnWorkspaceShutdown)
629 Вызывает MultiUserClient->Startup(ClientConfig, EConcertSyncSessionFlags::Default_MultiUserSession)
630 Записывает в ReplicationManager значение MakeShared<UE::MultiUserClient::Replication::FMultiUserReplicationManager>(MultiUserClient.ToSharedRef())
632 Ветка препроцессора — #if WITH_EDITOR
633   Если (GIsEditor)
635     Записывает в VisibilityColumnToggler значение MakeUnique<UE::MultiUserClient::FGameVisibilityColumnToggler>(MultiUserClient.ToSharedRef())
636     Записывает в DetailReplicationRowExtensionHandler значение MakeUnique<UE::MultiUserClient::Replication::FDetailRowExtensionHandler>( MultiUserClient.ToSharedRef(), ReplicationManager.ToSharedRef(), UE::MultiUserClient::FGetConcertBrowserWidget::CreateRaw(this, &FMultiUserClientModule::GetOrOpenBrowserTabContent) )
640     Записывает в SandboxIntegration значение MakeUnique<UE::MultiUserClient::FMultiUserSandboxIntegration>(MultiUserClient.ToSharedRef())
645 Вызывает RegisterUI()
646 Вызывает RegisterLogging()
```

<a id="sym-137610"></a>

## FMultiUserClientModule::ShutdownModule

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 649 · function

```
void FMultiUserClientModule::ShutdownModule()
```

AST · строки 649–664

```
651 Ветка препроцессора — #if WITH_EDITOR
652   Вызывает VisibilityColumnToggler.Reset()
653   Вызывает DetailReplicationRowExtensionHandler.Reset()
657 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
658 Вызывает HandleAppPreExit()
660 Вызывает OpenBrowserConsoleCommand.Reset()
661 Вызывает OpenSettingsConsoleCommand.Reset()
662 Вызывает DefaultConnectConsoleCommand.Reset()
663 Вызывает DisconnectConsoleCommand.Reset()
```

<a id="sym-137611"></a>

## FMultiUserClientModule::GetClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 666 · function

```
TSharedPtr<IConcertSyncClient> FMultiUserClientModule::GetClient() const
```

AST · строки 666–669

```
668 Возвращает MultiUserClient
```

<a id="sym-137612"></a>

## FMultiUserClientModule::GetReplication

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 671 · function

```
UE::MultiUserClient::IMultiUserReplication * FMultiUserClientModule::GetReplication() const
```

Возвращает результат ReplicationManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–674

```
673 Возвращает ReplicationManager.Get()
```

<a id="sym-137613"></a>

## FMultiUserClientModule::OpenBrowser

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 679 · function

```
void FMultiUserClientModule::OpenBrowser()
```

AST · строки 679–682

```
681 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(ConcertBrowserTabName))
```

<a id="sym-137614"></a>

## FMultiUserClientModule::OpenSettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 687 · function

```
void FMultiUserClientModule::OpenSettings()
```

AST · строки 687–695

```
689 Ветка препроцессора — #if WITH_EDITOR
690   Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
692     Вызывает SettingsModule->ShowViewer("Project", "Plugins", "Concert")
```

<a id="sym-137615"></a>

## FMultiUserClientModule::DefaultConnect

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 701 · function

```
bool FMultiUserClientModule::DefaultConnect()
```

AST · строки 701–710

```
703 Объявляет — IConcertClientRef ConcertClient = MultiUserClient->GetConcertClient();
704 Если (ConcertClient->CanAutoConnect() && ConcertClient->GetSessionConnectionStatus() == EConcertConnectionStatus::Disconnected)
706   Вызывает ConcertClient->StartAutoConnect()
707   Возвращает true
709 Возвращает false
```

<a id="sym-137616"></a>

## FMultiUserClientModule::DisconnectSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 715 · function

```
void FMultiUserClientModule::DisconnectSession()
```

Передаёт управление DisconnectSession с аргументами /*bAlwaysAskConfirmation*/false. Сам вызов записан как отдельная инструкция.

AST · строки 715–718

```
717 Вызывает DisconnectSession(/*bAlwaysAskConfirmation*/false)
```

<a id="sym-137617"></a>

## FMultiUserClientModule::DisconnectSession

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 723 · function

```
bool FMultiUserClientModule::DisconnectSession(bool bAlwaysAskConfirmation)
```

AST · строки 723–764

```
725 Объявляет — IConcertClientRef ConcertClient = MultiUserClient->GetConcertClient();
726 Если (TSharedPtr<IConcertClientSession> CurrentSession = ConcertClient->GetCurrentSession())
728   Объявляет — EAppReturnType::Type RetType = EAppReturnType::No;
731   Если (ConcertClient->IsOwnerOf(CurrentSession->GetSessionInfo()) && WorkspaceFrontend->HasSessionChanges())
733     Записывает в RetType значение FMessageDialog::Open(EAppMsgType::YesNoCancel, EAppReturnType::No, LOCTEXT("OwnerDisconnectWarn", "You are about to leave a session containing changes. Do you want to persist the changes?"))
734     Если (RetType == EAppReturnType::Yes)
736       Объявляет — bool UserCanceledPersist = !WorkspaceFrontend->PromptPersistSessionChanges();
737       Если (UserCanceledPersist)
739         Возвращает false
743   Иначе
743     Если (bAlwaysAskConfirmation)
745       Записывает в RetType значение FMessageDialog::Open(EAppMsgType::YesNoCancel, EAppReturnType::No, FText::Format(LOCTEXT("LeaveSessionConfirmation", "You are about to leave {0} session. Do you want to continue?"), FText::AsCultureInvariant(CurrentSession->GetSessionInfo().SessionName)))
746       Если (RetType != EAppReturnType::Yes)
748         Возвращает false
752   Объявляет — bool bCanDisconnect = (RetType != EAppReturnType::Cancel);
753   Если (bCanDisconnect && CurrentSession->GetConnectionStatus() != EConcertConnectionStatus::Disconnected)
755     Вызывает ConcertClient->DisconnectSession()
758 Иначе
758   Если (ConcertClient->IsAutoConnecting())
760     Вызывает ConcertClient->StopAutoConnect()
763 Возвращает true
```

<a id="sym-137618"></a>

## FMultiUserClientModule::RegisterTabSpawner

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 766 · function

```
void FMultiUserClientModule::RegisterTabSpawner(const TSharedPtr<FWorkspaceItem> & WorkspaceGroup)
```

AST · строки 766–795

```
768 Если (bHasRegisteredTabSpawners)
770   Вызывает UnregisterTabSpawner()
772 Записывает в bHasRegisteredTabSpawners значение true
774 Объявляет — FTabSpawnerEntry& BrowserSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(ConcertBrowserTabName, FOnSpawnTab::CreateRaw(this, &FMultiUserClientModule::SpawnConcertBrowserTab)) .SetIcon(FSlateIcon(FConcertFrontendStyle::GetStyleSetName(), TEXT("Concert.MultiUser"))) .SetDisplayName(LOCTEXT("BrowserTabTitle", "Multi-User Browser")) .SetTooltipText(LOCTEXT("BrowserTooltipText", "Open the Multi-User session browser")) .SetMenuType(ETabSpawnerMenuType::Enabled);
781 Если (WorkspaceGroup.IsValid())
783   Вызывает BrowserSpawnerEntry.SetGroup(WorkspaceGroup.ToSharedRef())
786 Ветка препроцессора — #if WITH_EDITOR
787   Если (SandboxIntegration)
789     Вызывает SandboxIntegration->GetEntryPoint()->OnSummonProviderUI().AddLambda([] { FGlobalTabmanager::Get()->TryInvokeTab(ConcertBrowserTabName); })
```

<a id="sym-137619"></a>

## FMultiUserClientModule::RegisterTabSpawner::__anon63ed13200302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 790 · function

```
FMultiUserClientModule::RegisterTabSpawner::__anon63ed13200302
```

Лямбда AST · строки 790–792

```
789 Захват лямбды — []
791 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(ConcertBrowserTabName)
```

<a id="sym-137620"></a>

## FMultiUserClientModule::UnregisterTabSpawner

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 797 · function

```
void FMultiUserClientModule::UnregisterTabSpawner()
```

AST · строки 797–801

```
799 Записывает в bHasRegisteredTabSpawners значение false
800 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(ConcertBrowserTabName)
```

<a id="sym-137621"></a>

## FMultiUserClientModule::OnWorkspaceStartup

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 804 · function

```
void FMultiUserClientModule::OnWorkspaceStartup(const TSharedPtr<IConcertClientWorkspace> & InWorkspace)
```

AST · строки 804–807

```
805 Пустое тело функции.
```

<a id="sym-137622"></a>

## FMultiUserClientModule::OnWorkspaceShutdown

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 809 · function

```
void FMultiUserClientModule::OnWorkspaceShutdown(const TSharedPtr<IConcertClientWorkspace> & InWorkspace)
```

AST · строки 809–812

```
810 Пустое тело функции.
```

<a id="sym-137623"></a>

## FMultiUserClientModule::HandlePackageTooLargeError

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 814 · function

```
void FMultiUserClientModule::HandlePackageTooLargeError(const FConcertPackageInfo & PackageInfo,int64 PackageSize,int64 MaxPackageSizeSupported)
```

AST · строки 814–832

```
816 Если (PackageInfo.PackageUpdateType == EConcertPackageUpdateType::Added)
818   Вызывает UE_LOGF(LogConcert, Warning, "The newly added package '%ls' was too large (%ls) to be synchronized on other Multi-User clients. It is recommended to save the package, leave and persist the session, submit the file to the revision control, sync all clients to this submit and create a new session.", *PackageInfo.PackageName.ToString(), *FText::AsMemory(PackageSize).ToString())
820 Иначе
820   Если (PackageInfo.PackageUpdateType == EConcertPackageUpdateType::Saved)
822     Вызывает UE_LOGF(LogConcert, Warning, "The saved package '%ls' was too large (%ls) to be synchronized on other Multi-User clients. It is recommended to leave and persist the session, submit the file to the revision control, sync all clients to this submit and create a new session.", *PackageInfo.PackageName.ToString(), *FText::AsMemory(PackageSize).ToString())
824   Иначе
824     Если (PackageInfo.PackageUpdateType == EConcertPackageUpdateType::Renamed)
826       Вызывает UE_LOGF(LogConcert, Warning, "The renamed package '%ls' was too large (%ls) to be synchronized on other Multi-User clients. It is recommended to leave and persist the session, submit the file to the revision control, sync all clients to this submit and create a new session.", *PackageInfo.NewPackageName.ToString(), *FText::AsMemory(PackageSize).ToString())
828     Иначе
830       Вызывает UE_LOGF(LogConcert, Error, "A package event on package '%ls' was unexpectedly ignored because the package was too large (%ls).", *PackageInfo.PackageName.ToString(), *FText::AsMemory(PackageSize).ToString())
```

<a id="sym-137624"></a>

## FMultiUserClientModule::RegisterUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 834 · function

```
void FMultiUserClientModule::RegisterUI()
```

AST · строки 834–863

```
836 Записывает в bHasRegisteredTabSpawners значение false
839 Вызывает FConcertFrontendStyle::Initialize()
840 Вызывает UE::MultiUserClient::FMultiUserReplicationStyle::Initialize()
843 Вызывает FModuleManager::LoadModuleChecked<IEditorStyleModule>("EditorStyle")
845 Ветка препроцессора — #if WITH_EDITOR
846   Вызывает RegisterTabSpawner(WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory())
849   Вызывает RegisterWorkspaceUI()
850   Вызывает RegisterSettings()
853   Если (MultiUserClient->GetConcertClient()->GetConfiguration()->bInstallEditorToolbarButton)
855     Вызывает AddEditorToolbarButton()
857   Ветка препроцессора — #else
858     Вызывает RegisterTabSpawner(TSharedPtr<FWorkspaceItem>())
862 Вызывает RegisterConsoleCommands()
```

<a id="sym-137625"></a>

## FMultiUserClientModule::UnregisterUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 865 · function

```
void FMultiUserClientModule::UnregisterUI()
```

AST · строки 865–877

```
867 Вызывает UnregisterTabSpawner()
869 Ветка препроцессора — #if WITH_EDITOR
870   Вызывает FConcertFrontendStyle::Shutdown()
871   Вызывает UE::MultiUserClient::FMultiUserReplicationStyle::Shutdown()
873   Вызывает UnregisterWorkspaceUI()
874   Вызывает UnregisterSettings()
875   Вызывает RemoveEditorToolbarButton()
```

<a id="sym-137626"></a>

## FMultiUserClientModule::RegisterLogging

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 879 · function

```
void FMultiUserClientModule::RegisterLogging()
```

AST · строки 879–887

```
881 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
882 Объявляет — FMessageLogInitializationOptions MessageLogOptions;
883 Записывает в MessageLogOptions.bShowPages значение true
884 Записывает в MessageLogOptions.bAllowClear значение true
885 Записывает в MessageLogOptions.MaxPageCount значение 5
886 Вызывает MessageLogModule.RegisterLogListing(TEXT("Concert"), LOCTEXT("ConcertLogLabel", "Multi-User"))
```

<a id="sym-137627"></a>

## FMultiUserClientModule::UnregisterLogging

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 889 · function

```
void FMultiUserClientModule::UnregisterLogging()
```

AST · строки 889–893

```
891 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
892 Вызывает MessageLogModule.UnregisterLogListing(TEXT("Concert"))
```

<a id="sym-137628"></a>

## FMultiUserClientModule::RegisterConsoleCommands

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 895 · function

```
void FMultiUserClientModule::RegisterConsoleCommands()
```

AST · строки 895–925

```
897 Ветка препроцессора — #if WITH_EDITOR
898   Если (!IsRunningGame())
900     Записывает в OpenBrowserConsoleCommand значение MakeUnique<FAutoConsoleCommand>( TEXT("Concert.OpenBrowser"), TEXT("Open the Multi-User session browser"), FExecuteAction::CreateRaw(this, &FMultiUserClientModule::OpenBrowser) )
906     Записывает в OpenSettingsConsoleCommand значение MakeUnique<FAutoConsoleCommand>( TEXT("Concert.OpenSettings"), TEXT("Open the Multi-User settings"), FExecuteAction::CreateRaw(this, &FMultiUserClientModule::OpenSettings) )
914 Записывает в DefaultConnectConsoleCommand значение MakeUnique<FAutoConsoleCommand>( TEXT("Concert.DefaultConnect"), TEXT("Connect to the default Multi-User session (as defined in the Multi-User settings)"), FExecuteAction::CreateLambda([this]() { DefaultConnect(); }) )
920 Записывает в DisconnectConsoleCommand значение MakeUnique<FAutoConsoleCommand>( TEXT("Concert.Disconnect"), TEXT("Disconnect from the current session"), FExecuteAction::CreateRaw(this, &FMultiUserClientModule::DisconnectSession) )
```

<a id="sym-137629"></a>

## FMultiUserClientModule::RegisterConsoleCommands::__anon63ed13200402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 917 · function

```
FMultiUserClientModule::RegisterConsoleCommands::__anon63ed13200402()
```

Лямбда AST · строки 917–917

```
917 Захват лямбды — [this]
917 Вызывает DefaultConnect()
```

<a id="sym-137630"></a>

## FMultiUserClientModule::HandleAppPreExit

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 928 · function

```
void FMultiUserClientModule::HandleAppPreExit()
```

AST · строки 928–948

```
931 Если (!UObjectInitialized())
933   Завершает вызов без значения
936 Вызывает UnregisterUI()
937 Вызывает UnregisterLogging()
939 Если (MultiUserClient)
941   Вызывает MultiUserClient->OnWorkspaceStartup().RemoveAll(this)
942   Вызывает MultiUserClient->OnWorkspaceShutdown().RemoveAll(this)
944   Вызывает MultiUserClient->GetConcertClient()->OnGetPreConnectionTasks().RemoveAll(this)
945   Вызывает MultiUserClient->Shutdown()
946   Вызывает MultiUserClient.Reset()
```

<a id="sym-137631"></a>

## FMultiUserClientModule::GetPreConnectionTasks

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 950 · function

```
void FMultiUserClientModule::GetPreConnectionTasks(const IConcertClient & InClient,TArray<TUniquePtr<IConcertClientConnectionTask>> & OutTasks)
```

AST · строки 950–965

```
952 Объявляет — const TCHAR* CommandLine = FCommandLine::Get();
953 Объявляет — bool bSkipSCChecks = FParse::Param(CommandLine, TEXT("-CONCERTSKIPSOURCECONTROLCHECKS"));
954 Вызывает FParse::Bool(CommandLine, TEXT("-CONCERTSKIPSOURCECONTROLCHECKS="), bSkipSCChecks)
956 Если (!bSkipSCChecks)
958   Вызывает OutTasks.Emplace(MakeUnique<FConcertClientConnectionSourceControlValidationTask>(InClient.GetConfiguration()))
960 Иначе
962   Вызывает UE_LOGF(LogConcert, Display, "Source control validation task was bypassed.")
964 Вызывает OutTasks.Emplace(MakeUnique<FConcertClientConnectionDirtyPackagesValidationTask>(InClient.GetConfiguration()))
```

<a id="sym-137632"></a>

## FMultiUserClientModule::GetToolbarButtonIconTitle

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 968 · function

```
FText FMultiUserClientModule::GetToolbarButtonIconTitle() const
```

AST · строки 968–992

```
970 Объявляет — IConcertClientRef ConcertClient = MultiUserClient->GetConcertClient();
973 Если (ConcertClient->GetSessionConnectionStatus() == EConcertConnectionStatus::Connected)
975   Возвращает LOCTEXT("Leave", "Leave")
979 Если (ConcertClient->IsAutoConnecting())
981   Возвращает LOCTEXT("Cancel", "Cancel")
985 Если (ConcertClient->CanAutoConnect())
987   Возвращает LOCTEXT("Join", "Join")
991 Возвращает LOCTEXT("Browse", "Browse")
```

<a id="sym-137633"></a>

## FMultiUserClientModule::GetToolbarButtonIcon

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 995 · function

```
FSlateIcon FMultiUserClientModule::GetToolbarButtonIcon() const
```

AST · строки 995–1012

```
997 Объявляет — IConcertClientRef ConcertClient = MultiUserClient->GetConcertClient();
998 Если (ConcertClient->GetSessionConnectionStatus() == EConcertConnectionStatus::Connected)
1000   Возвращает FSlateIcon(FConcertFrontendStyle::GetStyleSetName(), "Concert.Leave", "Concert.Leave.Small")
1002 Иначе
1002   Если (ConcertClient->IsAutoConnecting())
1004     Возвращает FSlateIcon(FConcertFrontendStyle::GetStyleSetName(), "Concert.Cancel", "Concert.Cancel.Small")
1006   Иначе
1006     Если (ConcertClient->CanAutoConnect())
1008       Возвращает FSlateIcon(FConcertFrontendStyle::GetStyleSetName(), "Concert.Join", "Concert.Join.Small")
1011 Возвращает FSlateIcon(FConcertFrontendStyle::GetStyleSetName(), "Concert.Browse", "Concert.Browse.Small")
```

<a id="sym-137634"></a>

## FMultiUserClientModule::GetToolbarButtonTooltip

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1015 · function

```
FText FMultiUserClientModule::GetToolbarButtonTooltip() const
```

AST · строки 1015–1050

```
1017 Объявляет — IConcertClientRef ConcertClient = MultiUserClient->GetConcertClient();
1020 Если (ConcertClient->GetSessionConnectionStatus() == EConcertConnectionStatus::Connected)
1022   Возвращает FText::Format(LOCTEXT("LeaveTooltip", "Leave '{0}' session."), FText::FromString(ConcertClient->GetCurrentSession()->GetSessionInfo().SessionName))
1026 Если (ConcertClient->IsAutoConnecting())
1028   Объявляет — const UConcertClientConfig* ClientConfig = ConcertClient->GetConfiguration();
1029   Вызывает check(ClientConfig)
1030   Возвращает FText::Format(LOCTEXT("CancelJoinTooltip", "Cancel joining default session '{0}'."), FText::FromString(ClientConfig->DefaultSessionName))
1034 Если (ConcertClient->CanAutoConnect())
1036   Если (bHasRequiredCommunicationPluginEnabled)
1038     Объявляет — const UConcertClientConfig* ClientConfig = ConcertClient->GetConfiguration();
1039     Вызывает check(ClientConfig)
1040     Возвращает FText::Format(LOCTEXT("JoinTooltip", "Join default session '{0}'"), FText::FromString(ClientConfig->DefaultSessionName))
1042   Иначе
1044     Возвращает MultiUserClientUtils::GetNoCompatibleCommunicationPluginEnabledText()
1049 Возвращает LOCTEXT("BrowseTooltip", "Open session browser")
```

<a id="sym-137635"></a>

## FMultiUserClientModule::IsToolbarButtonEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1052 · function

```
bool FMultiUserClientModule::IsToolbarButtonEnabled()
```

AST · строки 1052–1060

```
1054 Объявляет — IConcertClientRef ConcertClient = MultiUserClient->GetConcertClient();
1055 Если (ConcertClient->CanAutoConnect())
1057   Возвращает bHasRequiredCommunicationPluginEnabled
1059 Возвращает true
```

<a id="sym-137636"></a>

## FMultiUserClientModule::OnToolbarButtonClicked

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1062 · function

```
void FMultiUserClientModule::OnToolbarButtonClicked()
```

AST · строки 1062–1092

```
1064 Если (bHasRequiredCommunicationPluginEnabled)
1066   Объявляет — IConcertClientRef ConcertClient = MultiUserClient->GetConcertClient();
1069   Если (ConcertClient->GetSessionConnectionStatus() == EConcertConnectionStatus::Connected)
1071     Вызывает DisconnectSession()
1072     Завершает вызов без значения
1076   Если (ConcertClient->IsAutoConnecting())
1078     Вызывает ConcertClient->StopAutoConnect()
1079     Завершает вызов без значения
1083   Если (ConcertClient->CanAutoConnect())
1085     Вызывает ConcertClient->StartAutoConnect()
1086     Завершает вызов без значения
1091 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(ConcertBrowserTabName))
```

<a id="sym-137637"></a>

## FMultiUserClientModule::GetOrOpenBrowserTabContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1094 · function

```
TSharedPtr<SConcertBrowser> FMultiUserClientModule::GetOrOpenBrowserTabContent() const
```

AST · строки 1094–1099

```
1097 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(ConcertBrowserTabName))
1098 Возвращает BrowserTab.Pin()
```

<a id="sym-137638"></a>

## FMultiUserClientModule::SpawnConcertBrowserTab

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1107 · function

```
TSharedRef<SDockTab> FMultiUserClientModule::SpawnConcertBrowserTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 1107–1121

```
1109 Объявляет — TSharedPtr<UE::FileSandboxUI::IExternalSandboxActiveViewModel> ExternalSandboxViewModel;
1110 Ветка препроцессора — #if WITH_EDITOR
1111   Записывает в ExternalSandboxViewModel значение SandboxIntegration ? SandboxIntegration->GetExternalSandboxViewModel().ToSharedPtr() : nullptr
1114 Возвращает SNew(SDockTab) .TabRole(NomadTab) [ SAssignNew(BrowserTab, SConcertBrowser, MultiUserClient.ToSharedRef(), ReplicationManager.ToSharedRef(), ExternalSandboxViewModel ) ]
```

<a id="sym-137639"></a>

## FMultiUserClientModule::GetConfiguredMultiUserServerExePathname

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1123 · function

```
FString FMultiUserClientModule::GetConfiguredMultiUserServerExePathname()
```

AST · строки 1123–1126

```
1125 Возвращает GetMultiUserServerExePathname(GetMutableDefault<UConcertClientConfig>()->ServerType)
```

<a id="sym-137640"></a>

## FMultiUserClientModule::GetMultiUserServerExePathname

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1128 · function

```
FString FMultiUserClientModule::GetMultiUserServerExePathname(const EConcertServerType ServerType)
```

AST · строки 1128–1142

```
1130 Вызывает check(ServerType == EConcertServerType::Console || ServerType == EConcertServerType::Slate)
1132 Объявляет — const FString MultiUserServerName(ServerType == EConcertServerType::Console ? MultiUserServerAppName : MultiUserSlateServerAppName);
1133 Объявляет — FString ServerPath = FPlatformProcess::GenerateApplicationPath(MultiUserServerName, FApp::GetBuildConfiguration());
1136 Если (!IFileManager::Get().FileExists(*ServerPath) && FApp::GetBuildConfiguration() != EBuildConfiguration::Development)
1138   Записывает в ServerPath значение FPlatformProcess::GenerateApplicationPath(MultiUserServerName, EBuildConfiguration::Development)
1141 Возвращает ServerPath
```

<a id="sym-137641"></a>

## FMultiUserClientModule::IsConcertServerRunning

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1144 · function

```
bool FMultiUserClientModule::IsConcertServerRunning()
```

AST · строки 1144–1151

```
1147 Объявляет — const FString ConsoleServerPath = GetMultiUserServerExePathname(EConcertServerType::Console);
1148 Объявляет — const FString SlateServerPath = GetMultiUserServerExePathname(EConcertServerType::Slate);
1149 Возвращает FPlatformProcess::IsApplicationRunning(*FPaths::GetCleanFilename(ConsoleServerPath)) || FPlatformProcess::IsApplicationRunning(*FPaths::GetCleanFilename(SlateServerPath))
```

<a id="sym-137642"></a>

## FMultiUserClientModule::LaunchConcertServer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1156 · function

```
TOptional<FProcHandle> FMultiUserClientModule::LaunchConcertServer(TOptional<FServerLaunchOverrides> LaunchOverrides={})
```

Границы Ctags · строки 1156–1215

```
1158 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
1159 Записывает в NotificationConfig.bKeepOpenOnFailure значение true
1160 Записывает в NotificationConfig.TitleText значение LOCTEXT("LaunchingUnrealMultiUserServer", "Launching Unreal Multi-User Server...")
1161 Записывает в NotificationConfig.LogCategory значение &LogConcert
1163 Объявляет — FAsyncTaskNotification Notification(NotificationConfig);
1166 Если (!bHasRequiredCommunicationPluginEnabled)
1168   Вызывает MultiUserClientUtils::LogNoCompatibleCommunicationPluginEnabled()
1172 Объявляет — FString ServerPath = GetConfiguredMultiUserServerExePathname();
1174 Объявляет — FText LaunchMultiUserErrorTitle = LOCTEXT("LaunchUnrealMultiUserServerErrorTitle", "Failed to Launch the Unreal Multi-User Server");
1175 Если (!IFileManager::Get().FileExists(*ServerPath))
1177   Вызывает Notification.SetComplete( LaunchMultiUserErrorTitle, LOCTEXT("LaunchUnrealMultiUserServerError_ExecutableMissing", "Could not find the executable. Have you compiled the Unreal Multi-User Server?"), false )
1182   Возвращает TOptional<FProcHandle>()
1186 Объявляет — FString ServerAppName = FPaths::GetCleanFilename(ServerPath);
1187 Если (FPlatformProcess::IsApplicationRunning(*ServerAppName))
1189   Вызывает Notification.SetComplete( LaunchMultiUserErrorTitle, LOCTEXT("LaunchUnrealMultiUserServerError_AlreadyRunning", "An Unreal Multi-User Server instance is already running."), false )
1194   Возвращает TOptional<FProcHandle>()
1197 Объявляет — FString CmdLineArgs = GenerateConcertServerCommandLine(LaunchOverrides);
1198 Объявляет — FProcHandle ProcHandle = FPlatformProcess::CreateProc(*ServerPath, *CmdLineArgs, true, false, false, nullptr, 0, nullptr, nullptr, nullptr);
1199 Если (ProcHandle.IsValid())
1201   Вызывает Notification.SetComplete( LOCTEXT("LaunchedUnrealMultiUserServer", "Launched Unreal Multi-User Server"), FText(), true)
1204   Возвращает ProcHandle
1206 Иначе
1208   Вызывает Notification.SetComplete( LaunchMultiUserErrorTitle, LOCTEXT("LaunchUnrealMultiUserServerError_InvalidHandle", "Failed to create the Multi-User Server process."), false)
1214 Возвращает TOptional<FProcHandle>()
```

<a id="sym-137643"></a>

## FMultiUserClientModule::ShutdownConcertServer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1217 · function

```
void FMultiUserClientModule::ShutdownConcertServer()
```

AST · строки 1217–1241

```
1219 Объявляет — auto GetCleanPath = [](EConcertServerType Type) -> FString { FString ServerPath = GetMultiUserServerExePathname(Type); ServerPath = FPaths::ConvertRelativePathToFull(ServerPath); FPaths::NormalizeDirectoryName(ServerPath); return ServerPath; };
1226 Объявляет — const FString ConsoleServerPath = GetCleanPath(EConcertServerType::Console);
1227 Объявляет — const FString SlateServerPath = GetCleanPath(EConcertServerType::Slate);
1229 Объявляет — FPlatformProcess::FProcEnumerator ProcIter;
1230 Цикл с условием — while (ProcIter.MoveNext())
1232   Объявляет — FPlatformProcess::FProcEnumInfo ProcInfo = ProcIter.GetCurrent();
1233   Объявляет — FString Candidate = ProcInfo.GetFullPath();
1234   Вызывает FPaths::NormalizeDirectoryName(Candidate)
1235   Если (Candidate == ConsoleServerPath || Candidate == SlateServerPath)
1237     Вызывает MultiUserClientUtil::KillProcess(ProcInfo.GetPID())
```

<a id="sym-137644"></a>

## FMultiUserClientModule::ShutdownConcertServer::__anon63ed13200502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1220 · function

```
FString FMultiUserClientModule::ShutdownConcertServer::__anon63ed13200502(EConcertServerType Type)
```

Лямбда AST · строки 1220–1225

```
1219 Захват лямбды — []
1221 Объявляет — FString ServerPath = GetMultiUserServerExePathname(Type);
1222 Записывает в ServerPath значение FPaths::ConvertRelativePathToFull(ServerPath)
1223 Вызывает FPaths::NormalizeDirectoryName(ServerPath)
1224 Возвращает ServerPath
```

<a id="sym-137645"></a>

## FMultiUserClientModule::RegisterWorkspaceUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1243 · function

```
void FMultiUserClientModule::RegisterWorkspaceUI()
```

AST · строки 1243–1248

```
1245 Записывает в WorkspaceFrontend значение MakeShared<FConcertWorkspaceUI>()
1246 Вызывает MultiUserClient->OnWorkspaceStartup().AddRaw(this, &FMultiUserClientModule::InstallWorkspaceUI)
1247 Вызывает MultiUserClient->OnWorkspaceShutdown().AddRaw(this, &FMultiUserClientModule::UninstallWorkspaceUI)
```

<a id="sym-137646"></a>

## FMultiUserClientModule::UnregisterWorkspaceUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1250 · function

```
void FMultiUserClientModule::UnregisterWorkspaceUI()
```

AST · строки 1250–1258

```
1252 Вызывает WorkspaceFrontend.Reset()
1253 Если (MultiUserClient.IsValid())
1255   Вызывает MultiUserClient->OnWorkspaceStartup().RemoveAll(this)
1256   Вызывает MultiUserClient->OnWorkspaceShutdown().RemoveAll(this)
```

<a id="sym-137647"></a>

## FMultiUserClientModule::InstallWorkspaceUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1260 · function

```
void FMultiUserClientModule::InstallWorkspaceUI(const TSharedPtr<IConcertClientWorkspace> & InClientWorkspace)
```

AST · строки 1260–1266

```
1262 Если (WorkspaceFrontend.IsValid())
1264   Вызывает WorkspaceFrontend->InstallWorkspaceExtensions(InClientWorkspace, MultiUserClient)
```

<a id="sym-137648"></a>

## FMultiUserClientModule::UninstallWorkspaceUI

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1268 · function

```
void FMultiUserClientModule::UninstallWorkspaceUI(const TSharedPtr<IConcertClientWorkspace> &)
```

AST · строки 1268–1274

```
1270 Если (WorkspaceFrontend.IsValid())
1272   Вызывает WorkspaceFrontend->UninstallWorspaceExtensions()
```

<a id="sym-137649"></a>

## FMultiUserClientModule::AddEditorToolbarButton

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1277 · function

```
void FMultiUserClientModule::AddEditorToolbarButton()
```

AST · строки 1277–1333

```
1279 Если (GIsEditor)
1282   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
1285   Вызывает FConcertUICommands::Register()
1286   Объявляет — const TSharedPtr<FUICommandList> CommandList = MakeShared<FUICommandList>();
1289   Вызывает CommandList->MapAction(FConcertUICommands::Get().TriggerToolbarButtonCmd, FExecuteAction::CreateRaw(this, &FMultiUserClientModule::OnToolbarButtonClicked), FCanExecuteAction::CreateRaw(this, &FMultiUserClientModule::IsToolbarButtonEnabled) )
1295   Вызывает CommandList->MapAction(FConcertUICommands::Get().OpenBrowser, FExecuteAction::CreateRaw(this, &FMultiUserClientModule::OpenBrowser) )
1300   Вызывает CommandList->MapAction(FConcertUICommands::Get().OpenSettings, FExecuteAction::CreateRaw(this, &FMultiUserClientModule::OpenSettings) )
1305   Вызывает CommandList->MapAction(FConcertUICommands::Get().LaunchServer, FExecuteAction::CreateLambda([this](){ LaunchConcertServer();} ) )
1309   Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.User");
1310   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("Concert");
1312   Объявляет — FToolMenuEntry ConcertButtonEntry = FToolMenuEntry::InitToolBarButton( FConcertUICommands::Get().TriggerToolbarButtonCmd, TAttribute<FText>::Create([this]() { return GetToolbarButtonIconTitle(); }), TAttribute<FText>::Create([this]() { return GetToolbarButtonTooltip(); }), TAttribute<FSlateIcon>::Create([this]() { return GetToolbarButtonIcon(); }) );
1318   Вызывает ConcertButtonEntry.SetCommandList(CommandList)
1320   Объявляет — const FToolMenuEntry ConcertComboEntry = FToolMenuEntry::InitComboButton( "ConcertToolbarMenu", FUIAction(), FOnGetContent::CreateStatic(&GenerateConcertMenuContent, CommandList.ToSharedRef()), LOCTEXT("ConcertToolbarMenu_Label", "Multi-User Utilities"), LOCTEXT("ConcertToolbarMenu_Tooltip", "Multi-User Commands"), FSlateIcon(), true //bInSimpleComboBox );
1330   Вызывает Section.AddEntry(ConcertButtonEntry)
1331   Вызывает Section.AddEntry(ConcertComboEntry)
```

<a id="sym-137650"></a>

## FMultiUserClientModule::AddEditorToolbarButton::__anon63ed13200602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1306 · function

```
FMultiUserClientModule::AddEditorToolbarButton::__anon63ed13200602()
```

Лямбда AST · строки 1306–1306

```
1306 Захват лямбды — [this]
1306 Вызывает LaunchConcertServer()
```

<a id="sym-137651"></a>

## FMultiUserClientModule::AddEditorToolbarButton::__anon63ed13200702

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1314 · function

```
FMultiUserClientModule::AddEditorToolbarButton::__anon63ed13200702()
```

Лямбда AST · строки 1314–1314

```
1314 Захват лямбды — [this]
1314 Возвращает GetToolbarButtonIconTitle()
```

<a id="sym-137652"></a>

## FMultiUserClientModule::AddEditorToolbarButton::__anon63ed13200802

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1315 · function

```
FMultiUserClientModule::AddEditorToolbarButton::__anon63ed13200802()
```

Лямбда AST · строки 1315–1315

```
1315 Захват лямбды — [this]
1315 Возвращает GetToolbarButtonTooltip()
```

<a id="sym-137653"></a>

## FMultiUserClientModule::AddEditorToolbarButton::__anon63ed13200902

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1316 · function

```
FMultiUserClientModule::AddEditorToolbarButton::__anon63ed13200902()
```

Лямбда AST · строки 1316–1316

```
1316 Захват лямбды — [this]
1316 Возвращает GetToolbarButtonIcon()
```

<a id="sym-137654"></a>

## FMultiUserClientModule::RemoveEditorToolbarButton

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1335 · function

```
void FMultiUserClientModule::RemoveEditorToolbarButton()
```

AST · строки 1335–1346

```
1337 Если (GIsEditor)
1339   Если (UObjectInitialized())
1341     Вызывает UToolMenus::Get()->RemoveSection("LevelEditor.LevelEditorToolBar.User", "Concert")
1344   Вызывает FConcertUICommands::Unregister()
```

<a id="sym-137655"></a>

## FMultiUserClientModule::RegisterSettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1348 · function

```
void FMultiUserClientModule::RegisterSettings()
```

AST · строки 1348–1381

```
1350 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
1351 Если (SettingsModule != nullptr)
1354   Объявляет — ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "Concert", LOCTEXT("ConcertFrontendSettingsName", "Multi-User Editing"), LOCTEXT("ConcertFrontendSettingsDescription", "Configure the Multi-User settings."), GetMutableDefault<UConcertClientConfig>() );
1360   Если (SettingsSection.IsValid())
1362     Вызывает SettingsSection->OnModified().BindRaw(this, &FMultiUserClientModule::HandleSettingsSaved)
1365   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "Concert Sync", LOCTEXT("ConcertFrontendSyncSettingsName", "Multi-User Transactions"), LOCTEXT("ConcertFrontendSyncSettingsDescription", "Configure the Multi-User Transactions settings."), GetMutableDefault<UConcertSyncConfig>() )
1371   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "Multi User", LOCTEXT("MultiUserReplicationSettingsName", "Multi-User Replication"), LOCTEXT("MultiUserReplicationSettingsDescription", "Configure the Multi-User Replication settings."), UMultiUserReplicationSettings::Get() )
1378   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1379   Вызывает PropertyModule.RegisterCustomClassLayout(UConcertClientConfig::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FMultiUserSettingsDetails::MakeInstance))
```

<a id="sym-137656"></a>

## FMultiUserClientModule::UnregisterSettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1383 · function

```
void FMultiUserClientModule::UnregisterSettings()
```

AST · строки 1383–1395

```
1385 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
1387 Если (SettingsModule != nullptr)
1389   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Concert")
1390   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Concert Sync")
1392   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1393   Вызывает PropertyModule.UnregisterCustomClassLayout(UConcertClientConfig::StaticClass()->GetFName())
```

<a id="sym-137657"></a>

## FMultiUserClientModule::HandleSettingsSaved

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1397 · function

```
bool FMultiUserClientModule::HandleSettingsSaved()
```

AST · строки 1397–1402

```
1399 Объявляет — IConcertClientRef ConcertClient = MultiUserClient->GetConcertClient();
1400 Вызывает ConcertClient->Configure(GetDefault<UConcertClientConfig>())
1401 Возвращает true
```

<a id="sym-137658"></a>

## FMultiUserClientModule::GenerateConcertServerCommandLine

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1406 · function

```
FString FMultiUserClientModule::GenerateConcertServerCommandLine(TOptional<FServerLaunchOverrides> LaunchOverrides) const
```

AST · строки 1406–1473

```
1410 Объявляет — FString CmdLine;
1411 Объявляет — FConfigFile* EngineConfig = GConfig ? GConfig->FindConfigFileWithBaseName(FName(TEXT("Engine"))) : nullptr;
1412 Если (EngineConfig)
1414   Объявляет — TArray<FString> Settings;
1415   Объявляет — FString Setting;
1418   Вызывает EngineConfig->GetString(TEXT("/Script/UdpMessaging.UdpMessagingSettings"), TEXT("UnicastEndpoint"), Setting)
1421   Объявляет — const UConcertClientConfig* ClientConfig = GetDefault<UConcertClientConfig>();
1422   Если (Setting.ParseIntoArray(Settings, TEXT(":"), false) == 2)
1424     Если (ClientConfig && ClientConfig->ClientSettings.ServerPort != 0)
1426       Записывает в Setting значение FString::Printf(TEXT("%s:%d"), *Settings[0], ClientConfig->ClientSettings.ServerPort)
1428     Иначе
1428       Если (Settings[1] != TEXT("0"))
1430         Объявляет — int32 Port = FCString::Atoi(*Settings[1]);
1431         Обновляет Port операцией += с 1
1432         Записывает в Setting значение FString::Printf(TEXT("%s:%d"), *Settings[0], Port)
1435   Записывает в CmdLine значение TEXT("-UDPMESSAGING_TRANSPORT_UNICAST=") + Setting
1438   Вызывает EngineConfig->GetString(TEXT("/Script/UdpMessaging.UdpMessagingSettings"), TEXT("MulticastEndpoint"), Setting)
1439   Обновляет CmdLine операцией += с TEXT(" -UDPMESSAGING_TRANSPORT_MULTICAST=") + Setting
1442   Вызывает Settings.Empty(1)
1443   Вызывает EngineConfig->GetArray(TEXT("/Script/UdpMessaging.UdpMessagingSettings"), TEXT("StaticEndpoints"), Settings)
1444   Если (Settings.Num() > 0)
1446     Обновляет CmdLine операцией += с TEXT(" -UDPMESSAGING_TRANSPORT_STATIC=")
1447     Обновляет CmdLine операцией += с Settings[0]
1448     Цикл — for (int32 i = 1; i < Settings.Num(); ++i)
1450       Обновляет CmdLine операцией += с ','
1451       Обновляет CmdLine операцией += с Settings[i]
1456   Объявляет — FString QuicUnicastEndpoint;
1457   Вызывает EngineConfig->GetString(TEXT("/Script/QuicMessaging.QuicMessagingSettings"), TEXT("UnicastEndpoint"), QuicUnicastEndpoint)
1458   Обновляет CmdLine операцией += с TEXT(" -QUICMESSAGING_TRANSPORT_UNICAST=") + QuicUnicastEndpoint
1460   Если (LaunchOverrides)
1462     Если (!LaunchOverrides->ServerName.IsEmpty())
1464       Обновляет CmdLine операцией += с FString::Printf(TEXT(" -CONCERTSERVER=\"%s\""), *(LaunchOverrides->ServerName))
1470 Обновляет CmdLine операцией += с TEXT(" -QUICMESSAGING_TRANSPORT_ISCLIENT=False")
1472 Возвращает CmdLine
```

<a id="sym-137659"></a>

## IMPLEMENT_MODULE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientModule.cpp, строка 1517 · prototype

```
IMPLEMENT_MODULE(FMultiUserClientModule,MultiUserClient)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-137660"></a>

## MultiUserClientUtils::IsUdpMessagingPluginEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientUtils.cpp, строка 13 · function

```
bool MultiUserClientUtils::IsUdpMessagingPluginEnabled()
```

AST · строки 13–20

```
15 Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("UdpMessaging")))
17   Возвращает Plugin->IsEnabled()
19 Возвращает false
```

<a id="sym-137661"></a>

## MultiUserClientUtils::HasServerCompatibleCommunicationPluginEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientUtils.cpp, строка 22 · function

```
bool MultiUserClientUtils::HasServerCompatibleCommunicationPluginEnabled()
```

AST · строки 22–27

```
25 Объявляет — static bool UdpMessagingAvailable = IsUdpMessagingPluginEnabled();
26 Возвращает UdpMessagingAvailable
```

<a id="sym-137662"></a>

## MultiUserClientUtils::GetServerCompatibleCommunicationPlugins

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientUtils.cpp, строка 29 · function

```
TArray<FString> MultiUserClientUtils::GetServerCompatibleCommunicationPlugins()
```

AST · строки 29–34

```
32 Возвращает TArray<FString>{ FString(TEXT("Udp Messaging")) }
```

<a id="sym-137663"></a>

## MultiUserClientUtils::GetNoCompatibleCommunicationPluginEnabledText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientUtils.cpp, строка 36 · function

```
FText MultiUserClientUtils::GetNoCompatibleCommunicationPluginEnabledText()
```

AST · строки 36–44

```
38 Объявляет — TArray<FString> CompatibleTransportPlugins;
39 Записывает в CompatibleTransportPlugins значение GetServerCompatibleCommunicationPlugins()
41 Возвращает CompatibleTransportPlugins.Num() == 1 ? FText::Format(LOCTEXT("MissingCommunicationPlugin_One", "Multi-User needs '{0}' plugin to function.\nEnable the plugin from 'Edit -> Plugins' menu"), FText::AsCultureInvariant(CompatibleTransportPlugins[0])) : FText::Format(LOCTEXT("MissingCommunicationPlugin_Many", "Multi-User needs one of the following plugins to function: {0}.\nEnable a plugin from 'Edit -> Plugins' menu"), FText::AsCultureInvariant(FString::Join(CompatibleTransportPlugins, TEXT(", "))))
```

<a id="sym-137664"></a>

## MultiUserClientUtils::LogNoCompatibleCommunicationPluginEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientUtils.cpp, строка 46 · function

```
void MultiUserClientUtils::LogNoCompatibleCommunicationPluginEnabled()
```

AST · строки 46–59

```
49 Объявляет — TArray<FString> CompatibleTransportPlugins;
50 Записывает в CompatibleTransportPlugins значение GetServerCompatibleCommunicationPlugins()
51 Если (CompatibleTransportPlugins.Num() == 1)
53   Вызывает UE_LOGF(LogConcert, Warning, "The '%ls' plugin is disabled. Multi-User requires '%ls' to function correctly", *CompatibleTransportPlugins[0], *CompatibleTransportPlugins[0])
55 Иначе
57   Вызывает UE_LOGF(LogConcert, Warning, "Multi-User requires one of the following plugins to function correctly: %ls", *FString::Join(CompatibleTransportPlugins, TEXT(", ")))
```

<a id="sym-137665"></a>

## MultiUserClientUtils::HasServerCompatibleCommunicationPluginEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientUtils.h, строка 11 · prototype

```
bool MultiUserClientUtils::HasServerCompatibleCommunicationPluginEnabled()
```

[Разбор связанной реализации](symbols-0138.md#sym-137661)

Комментарий исходника

```
Checks if the client has at least one server compatible transport plugin enabled, for example, 'UdpMessaging'.
```

<a id="sym-137666"></a>

## MultiUserClientUtils::GetServerCompatibleCommunicationPlugins

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientUtils.h, строка 14 · prototype

```
TArray<FString> MultiUserClientUtils::GetServerCompatibleCommunicationPlugins()
```

[Разбор связанной реализации](symbols-0138.md#sym-137662)

Комментарий исходника

```
Returns the list of compatible transport plugins usable by the client to communicate with the server, for example 'UdpMessaging'.
```

<a id="sym-137667"></a>

## MultiUserClientUtils::GetNoCompatibleCommunicationPluginEnabledText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientUtils.h, строка 17 · prototype

```
FText MultiUserClientUtils::GetNoCompatibleCommunicationPluginEnabledText()
```

[Разбор связанной реализации](symbols-0138.md#sym-137663)

Комментарий исходника

```
Returns a text saying that a communication plugin is missing to get Multi-User working.
```

<a id="sym-137668"></a>

## MultiUserClientUtils::LogNoCompatibleCommunicationPluginEnabled

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserClientUtils.h, строка 20 · prototype

```
void MultiUserClientUtils::LogNoCompatibleCommunicationPluginEnabled()
```

[Разбор связанной реализации](symbols-0138.md#sym-137664)

Комментарий исходника

```
Outputs a log saying that a communication plugin is missing to get Multi-User working.
```

<a id="sym-137669"></a>

## UE::MultiUserClient::FButtonColor::FButtonColor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserReplicationStyle.cpp, строка 25 · function

```
UE::MultiUserClient::FButtonColor::FButtonColor(const FLinearColor & Color)
```

AST · строки 25–33

```
27 Записывает в Normal значение Color * 0.8f
28 Записывает в Normal.A значение Color.A
29 Записывает в Hovered значение Color * 1.0f
30 Записывает в Hovered.A значение Color.A
31 Записывает в Pressed значение Color * 0.6f
32 Записывает в Pressed.A значение Color.A
```

<a id="sym-137670"></a>

## UE::MultiUserClient::FMultiUserReplicationStyle::InContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserReplicationStyle.cpp, строка 36 · function

```
FString UE::MultiUserClient::FMultiUserReplicationStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 36–40

```
38 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("MultiUserClient"))->GetContentDir();
39 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-137671"></a>

## UE::MultiUserClient::FMultiUserReplicationStyle::GetStyleSetName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserReplicationStyle.cpp, строка 44 · function

```
FName UE::MultiUserClient::FMultiUserReplicationStyle::GetStyleSetName()
```

AST · строки 44–47

```
46 Возвращает FName(TEXT("MultiUserReplicationStyle"))
```

<a id="sym-137672"></a>

## UE::MultiUserClient::FMultiUserReplicationStyle::Initialize

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserReplicationStyle.cpp, строка 49 · function

```
void UE::MultiUserClient::FMultiUserReplicationStyle::Initialize()
```

AST · строки 49–97

```
52 Если (StyleSet.IsValid())
54   Завершает вызов без значения
57 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(GetStyleSetName())
58 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
59 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
61 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
62 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
63 Объявляет — const FVector2D Icon48x48(48.0f, 48.0f);
65 Объявляет — const FLinearColor IconColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 1.f));
68 Вызывает StyleSet->Set("AllClients.Object.MuteToggle", 25.f)
69 Вызывает StyleSet->Set("AllClients.Object.OwnerSize", 200.f)
70 Вызывает StyleSet->Set("AllClients.Property.OwnerSize", 200.f)
73 Вызывает StyleSet->Set("AllClients.Reassignment.DisplayThrobberAfterSeconds", 0.2f)
76 Вызывает StyleSet->Set("MultiUser.Icons.AddProperty", new IMAGE_PLUGIN_BRUSH("icon_AddProperty_48x", Icon48x48, IconColorAndOpacity))
77 Вызывает StyleSet->Set("MultiUser.Icons.AddProperty.Small", new IMAGE_PLUGIN_BRUSH("icon_AddProperty_48x", Icon24x24, IconColorAndOpacity))
78 Вызывает StyleSet->Set("MultiUser.Icons.RemoveProperty", new IMAGE_PLUGIN_BRUSH("icon_RemoveProperty_48x", Icon48x48, IconColorAndOpacity))
79 Вызывает StyleSet->Set("MultiUser.Icons.RemoveProperty.Small", new IMAGE_PLUGIN_BRUSH("icon_RemoveProperty_48x", Icon24x24, IconColorAndOpacity))
82 Объявляет — FSlateImageBrush* PlayBrush = new IMAGE_PLUGIN_BRUSH("generic_play_16x", Icon16x16);
83 Объявляет — FSlateImageBrush* PauseBrush = new IMAGE_PLUGIN_BRUSH("generic_pause_16x", Icon16x16);
84 Вызывает StyleSet->Set("MultiUser.Icons.Play", PlayBrush)
85 Вызывает StyleSet->Set("MultiUser.Icons.Pause", PauseBrush)
86 Вызывает StyleSet->Set("AllClients.MuteToggle.Style", FCheckBoxStyle() .SetCheckBoxType(ESlateCheckBoxType::CheckBox) .SetUncheckedImage(IMAGE_PLUGIN_BRUSH("generic_pause_16x", Icon16x16, FStyleColors::Foreground)) .SetUncheckedHoveredImage(IMAGE_PLUGIN_BRUSH("generic_pause_16x", Icon16x16, FStyleColors::ForegroundHover)) .SetUncheckedPressedImage(IMAGE_PLUGIN_BRUSH("generic_pause_16x", Icon16x16, FStyleColors::ForegroundHover)) .SetCheckedImage(IMAGE_PLUGIN_BRUSH("generic_play_16x", Icon16x16, FStyleColors::Foreground)) .SetCheckedHoveredImage(IMAGE_PLUGIN_BRUSH("generic_play_16x", Icon16x16, FStyleColors::ForegroundHover)) .SetCheckedPressedImage(IMAGE_PLUGIN_BRUSH("generic_play_16x", Icon16x16, FStyleColors::ForegroundHover)) )
96 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-137673"></a>

## UE::MultiUserClient::FMultiUserReplicationStyle::Shutdown

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserReplicationStyle.cpp, строка 99 · function

```
void UE::MultiUserClient::FMultiUserReplicationStyle::Shutdown()
```

AST · строки 99–107

```
101 Если (StyleSet.IsValid())
103   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
104   Вызывает ensure(StyleSet.IsUnique())
105   Вызывает StyleSet.Reset()
```

<a id="sym-137674"></a>

## UE::MultiUserClient::FMultiUserReplicationStyle::Get

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserReplicationStyle.cpp, строка 109 · function

```
TSharedPtr<class ISlateStyle> UE::MultiUserClient::FMultiUserReplicationStyle::Get()
```

AST · строки 109–112

```
111 Возвращает StyleSet
```

<a id="sym-137675"></a>

## UE::MultiUserClient::FMultiUserReplicationStyle::Initialize

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserReplicationStyle.h, строка 21 · prototype

```
void UE::MultiUserClient::FMultiUserReplicationStyle::Initialize()
```

[Разбор связанной реализации](symbols-0138.md#sym-137672)

<a id="sym-137676"></a>

## UE::MultiUserClient::FMultiUserReplicationStyle::Shutdown

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserReplicationStyle.h, строка 22 · prototype

```
void UE::MultiUserClient::FMultiUserReplicationStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0138.md#sym-137673)

<a id="sym-137677"></a>

## UE::MultiUserClient::FMultiUserReplicationStyle::Get

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserReplicationStyle.h, строка 24 · prototype

```
TSharedPtr<ISlateStyle> UE::MultiUserClient::FMultiUserReplicationStyle::Get()
```

[Разбор связанной реализации](symbols-0138.md#sym-137674)

<a id="sym-137678"></a>

## UE::MultiUserClient::FMultiUserReplicationStyle::GetStyleSetName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserReplicationStyle.h, строка 26 · prototype

```
FName UE::MultiUserClient::FMultiUserReplicationStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0138.md#sym-137671)

<a id="sym-137679"></a>

## UE::MultiUserClient::FMultiUserReplicationStyle::InContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/MultiUserReplicationStyle.h, строка 30 · prototype

```
FString UE::MultiUserClient::FMultiUserReplicationStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0138.md#sym-137670)

<a id="sym-137680"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::FAuthorityChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.cpp, строка 11 · function

```
UE::MultiUserClient::Replication::FAuthorityChangeTracker::FAuthorityChangeTracker(const FGuid & InClientId,const IClientAuthoritySynchronizer & InAuthoritySynchronizer,FGlobalAuthorityCache & InAuthorityCache)
```

AST · строки 11–21

```
16 Инициализирует — : ClientId(InClientId) , AuthoritySynchronizer(InAuthoritySynchronizer) , AuthorityCache(InAuthorityCache)
20 Вызывает AuthorityCache.OnCacheChanged().AddRaw(this, &FAuthorityChangeTracker::OnClientChanged)
```

<a id="sym-137681"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::~FAuthorityChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.cpp, строка 23 · function

```
UE::MultiUserClient::Replication::FAuthorityChangeTracker::~FAuthorityChangeTracker()
```

AST · строки 23–27

```
26 Вызывает AuthorityCache.OnCacheChanged().RemoveAll(this)
```

<a id="sym-137682"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::SetAuthorityIfAllowed

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.cpp, строка 29 · function

```
void UE::MultiUserClient::Replication::FAuthorityChangeTracker::SetAuthorityIfAllowed(TConstArrayView<FSoftObjectPath> ObjectPaths,bool bNewAuthorityState)
```

AST · строки 29–49

```
31 Объявляет — bool bAddedAnything = false;
33 Перебор — for (const FSoftObjectPath& ObjectPath : ObjectPaths)
35   Объявляет — bool* bCurrentValue = NewAuthorityStates.Find(ObjectPath);
36   Объявляет — const bool bValueWasChanged = !bCurrentValue || *bCurrentValue != bNewAuthorityState;
38   Если (bValueWasChanged && CanSetAuthorityFor(ObjectPath))
40     Записывает в bAddedAnything значение true
41     Вызывает NewAuthorityStates.Add(ObjectPath, bNewAuthorityState)
45 Если (bAddedAnything)
47   Вызывает OnChangedOwnedObjectsDelegate.Broadcast()
```

<a id="sym-137683"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::ClearAuthorityChange

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.cpp, строка 51 · function

```
void UE::MultiUserClient::Replication::FAuthorityChangeTracker::ClearAuthorityChange(TConstArrayView<FSoftObjectPath> ObjectPaths)
```

AST · строки 51–57

```
53 Перебор — for (const FSoftObjectPath& ObjectPath : ObjectPaths)
55   Вызывает NewAuthorityStates.Remove(ObjectPath)
```

<a id="sym-137684"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::RefreshChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.cpp, строка 59 · function

```
void UE::MultiUserClient::Replication::FAuthorityChangeTracker::RefreshChanges()
```

AST · строки 59–73

```
61 Цикл — for (auto It = NewAuthorityStates.CreateIterator(); It; ++It)
63   Объявляет — const TPair<FSoftObjectPath, bool>& NewAuthorityState = *It;
64   Объявляет — const FSoftObjectPath& ObjectPath = NewAuthorityState.Key;
66   Объявляет — const bool bHasAuthority = AuthoritySynchronizer.HasAuthorityOver(ObjectPath);
67   Если (bHasAuthority == NewAuthorityState.Value || !CanSetAuthorityFor(ObjectPath))
70     Вызывает It.RemoveCurrent()
```

<a id="sym-137685"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::GetAuthorityStateAfterApplied

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.cpp, строка 75 · function

```
bool UE::MultiUserClient::Replication::FAuthorityChangeTracker::GetAuthorityStateAfterApplied(const FSoftObjectPath & ObjectPath) const
```

AST · строки 75–79

```
77 Объявляет — const bool* ChangeValue = NewAuthorityStates.Find(ObjectPath);
78 Возвращает ChangeValue ? *ChangeValue : AuthoritySynchronizer.HasAuthorityOver(ObjectPath)
```

<a id="sym-137686"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::CanSetAuthorityFor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.cpp, строка 81 · function

```
bool UE::MultiUserClient::Replication::FAuthorityChangeTracker::CanSetAuthorityFor(const FSoftObjectPath & ObjectPath) const
```

AST · строки 81–84

```
83 Возвращает GetChangeAuthorityMutability(ObjectPath) == EAuthorityMutability::Allowed
```

<a id="sym-137687"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::GetChangeAuthorityMutability

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.cpp, строка 86 · function

```
EAuthorityMutability UE::MultiUserClient::Replication::FAuthorityChangeTracker::GetChangeAuthorityMutability(const FSoftObjectPath & ObjectPath) const
```

Возвращает результат AuthorityCache.CanClientTakeAuthorityAfterSubmission с аргументами ObjectPath, ClientId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает AuthorityCache.CanClientTakeAuthorityAfterSubmission(ObjectPath, ClientId)
```

<a id="sym-137688"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::BuildChangeRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.cpp, строка 91 · function

```
TOptional<FConcertReplication_ChangeAuthority_Request> UE::MultiUserClient::Replication::FAuthorityChangeTracker::BuildChangeRequest(const FGuid & StreamId) const
```

AST · строки 91–112

```
93 Если (NewAuthorityStates.IsEmpty())
95   Возвращает {}
98 Объявляет — FConcertReplication_ChangeAuthority_Request ChangeRequest;
99 Перебор — for (const TPair<FSoftObjectPath, bool>& NewAuthorityState : NewAuthorityStates)
101   Если (NewAuthorityState.Value)
103     Записывает в ChangeRequest.TakeAuthority.Add(NewAuthorityState.Key).StreamIds значение { StreamId }
105   Иначе
107     Записывает в ChangeRequest.ReleaseAuthority.Add(NewAuthorityState.Key).StreamIds значение { StreamId }
111 Возвращает ChangeRequest
```

<a id="sym-137689"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::FAuthorityChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.h, строка 30 · prototype

```
UE::MultiUserClient::Replication::FAuthorityChangeTracker::FAuthorityChangeTracker(const FGuid & InClientId,const IClientAuthoritySynchronizer & InAuthoritySynchronizer UE_LIFETIMEBOUND,FGlobalAuthorityCache & InAuthorityCache UE_LIFETIMEBOUND)
```

Комментарий исходника

```
@param InClientId The endpoint ID of the owning client
@param InAuthoritySynchronizer Used to get the authority state on the server. The caller ensures it outlives the constructed instance.
@param InAuthorityCache Used to predict authority conflicts. The caller ensures it outlives the constructed instance.
```

<a id="sym-137690"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::~FAuthorityChangeTracker

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.h, строка 31 · prototype

```
UE::MultiUserClient::Replication::FAuthorityChangeTracker::~FAuthorityChangeTracker()
```

[Разбор связанной реализации](symbols-0138.md#sym-137681)

<a id="sym-137691"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::SetAuthorityIfAllowed

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.h, строка 34 · prototype

```
void UE::MultiUserClient::Replication::FAuthorityChangeTracker::SetAuthorityIfAllowed(TConstArrayView<FSoftObjectPath> ObjectPaths,bool bNewAuthorityState)
```

[Разбор связанной реализации](symbols-0138.md#sym-137682)

Комментарий исходника

```
Marks that the authority should be changed to bNewAuthorityState.
```

<a id="sym-137692"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::ClearAuthorityChange

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.h, строка 36 · prototype

```
void UE::MultiUserClient::Replication::FAuthorityChangeTracker::ClearAuthorityChange(TConstArrayView<FSoftObjectPath> ObjectPaths)
```

[Разбор связанной реализации](symbols-0138.md#sym-137683)

Комментарий исходника

```
Reverts any local, unsubmitted changes made for the ObjectPaths.
```

<a id="sym-137693"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::RefreshChanges

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.h, строка 39 · prototype

```
void UE::MultiUserClient::Replication::FAuthorityChangeTracker::RefreshChanges()
```

[Разбор связанной реализации](symbols-0138.md#sym-137684)

Комментарий исходника

```
Diffs NewAuthorityStates to the current authority states and removes entries.
```

<a id="sym-137694"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::GetAuthorityStateAfterApplied

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.h, строка 42 · prototype

```
bool UE::MultiUserClient::Replication::FAuthorityChangeTracker::GetAuthorityStateAfterApplied(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137685)

Комментарий исходника

```
Gets the authority state the object will have if the changes are applied.
```

<a id="sym-137695"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::CanSetAuthorityFor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.h, строка 45 · prototype

```
bool UE::MultiUserClient::Replication::FAuthorityChangeTracker::CanSetAuthorityFor(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137686)

Комментарий исходника

```
@return Whether it is valid to set authority for the given ObjectPath: that is if the object has properties registered.
```

<a id="sym-137696"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::GetChangeAuthorityMutability

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.h, строка 47 · prototype

```
EAuthorityMutability UE::MultiUserClient::Replication::FAuthorityChangeTracker::GetChangeAuthorityMutability(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137687)

Комментарий исходника

```
@return Detailed information why the object's authority can or cannot be changed.
```

<a id="sym-137697"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::BuildChangeRequest

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.h, строка 50 · prototype

```
TOptional<FConcertReplication_ChangeAuthority_Request> UE::MultiUserClient::Replication::FAuthorityChangeTracker::BuildChangeRequest(const FGuid & StreamId) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137688)

Комментарий исходника

```
Builds a change request from the local changes, if there are changes.
```

<a id="sym-137698"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.h, строка 53 · prototype

```
UE::MultiUserClient::Replication::FAuthorityChangeTracker::DECLARE_MULTICAST_DELEGATE(FOnAuthorityChangeMade)
```

Явное объявление · строки 53–53

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAuthorityChangeMade). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-137699"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::OnChangedOwnedObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.h, строка 54 · function

```
FOnAuthorityChangeMade & UE::MultiUserClient::Replication::FAuthorityChangeTracker::OnChangedOwnedObjects()
```

Границы Ctags · строки 54–54

```
54 Возвращает OnChangedOwnedObjectsDelegate
```

<a id="sym-137700"></a>

## UE::MultiUserClient::Replication::FAuthorityChangeTracker::OnClientChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthorityChangeTracker.h, строка 72 · function

```
void UE::MultiUserClient::Replication::FAuthorityChangeTracker::OnClientChanged(const FGuid & Guid)
```

Передаёт управление RefreshChanges без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–72

```
72 Вызывает RefreshChanges()
```

<a id="sym-137701"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::FAuthoritySynchronizer_LocalClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_LocalClient.cpp, строка 10 · function

```
UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::FAuthoritySynchronizer_LocalClient(TSharedRef<IConcertSyncClient> InClient)
```

AST · строки 10–18

```
11 Инициализирует — : Client(MoveTemp(InClient))
13 Объявляет — IConcertClientReplicationManager* ReplicationManager = Client->GetReplicationManager();
14 Если (ensure(ReplicationManager))
16   Вызывает ReplicationManager->OnPostAuthorityChanged().AddRaw(this, &FAuthoritySynchronizer_LocalClient::OnAuthorityChanged)
```

<a id="sym-137702"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::~FAuthoritySynchronizer_LocalClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_LocalClient.cpp, строка 20 · function

```
UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::~FAuthoritySynchronizer_LocalClient()
```

AST · строки 20–26

```
22 Если (IConcertClientReplicationManager* ReplicationManager = Client->GetReplicationManager())
24   Вызывает ReplicationManager->OnPostAuthorityChanged().RemoveAll(this)
```

<a id="sym-137703"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::HasAuthorityOver

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_LocalClient.cpp, строка 28 · function

```
bool UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::HasAuthorityOver(const FSoftObjectPath & ObjectPath) const
```

AST · строки 28–32

```
30 Объявляет — const IConcertClientReplicationManager* ReplicationManager = Client->GetReplicationManager();
31 Возвращает ensure(ReplicationManager) && !ReplicationManager->GetClientOwnedStreamsForObject(ObjectPath).IsEmpty()
```

<a id="sym-137704"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::HasAnyAuthority

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_LocalClient.cpp, строка 34 · function

```
bool UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::HasAnyAuthority() const
```

AST · строки 34–49

```
36 Объявляет — const IConcertClientReplicationManager* ReplicationManager = Client->GetReplicationManager();
37 Если (!ensure(ReplicationManager))
39   Возвращает false
42 Объявляет — bool bReached = false;
43 Вызывает ReplicationManager->ForEachClientOwnedObject([&bReached](const FSoftObjectPath& Object, TSet<FGuid>&& OwningStreams) { bReached = true; return EBreakBehavior::Break; })
48 Возвращает bReached
```

<a id="sym-137705"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::HasAnyAuthority::__anon6ff67fd20102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_LocalClient.cpp, строка 44 · function

```
UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::HasAnyAuthority::__anon6ff67fd20102(const FSoftObjectPath& Object, TSet<FGuid>&& OwningStreams)
```

Лямбда AST · строки 44–47

```
43 Захват лямбды — [&bReached]
45 Записывает в bReached значение true
46 Возвращает EBreakBehavior::Break
```

<a id="sym-137706"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::OnAuthorityChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_LocalClient.cpp, строка 51 · function

```
void UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::OnAuthorityChanged() const
```

Передаёт управление OnServerStateChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает OnServerStateChangedDelegate.Broadcast()
```

<a id="sym-137707"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::FAuthoritySynchronizer_LocalClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_LocalClient.h, строка 16 · prototype

```
UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::FAuthoritySynchronizer_LocalClient(TSharedRef<IConcertSyncClient> InClient)
```

[Разбор связанной реализации](symbols-0138.md#sym-137701)

<a id="sym-137708"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::HasAuthorityOver

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_LocalClient.h, строка 20 · prototype

```
bool UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::HasAuthorityOver(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137703)

Комментарий исходника

```
~ Begin IClientAuthoritySynchronizer Interface
```

<a id="sym-137709"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::HasAnyAuthority

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_LocalClient.h, строка 21 · prototype

```
bool UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::HasAnyAuthority() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137704)

<a id="sym-137710"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::OnAuthorityChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_LocalClient.h, строка 29 · prototype

```
void UE::MultiUserClient::Replication::FAuthoritySynchronizer_LocalClient::OnAuthorityChanged() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137706)

<a id="sym-137711"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_RemoteClient::FAuthoritySynchronizer_RemoteClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_RemoteClient.cpp, строка 9 · function

```
UE::MultiUserClient::Replication::FAuthoritySynchronizer_RemoteClient::FAuthoritySynchronizer_RemoteClient(const FGuid & RemoteEndpointId,FStreamAndAuthorityQueryService & InQueryService)
```

AST · строки 9–17

```
10 Инициализирует — : QueryService(InQueryService) , QueryStreamHandle( QueryService.RegisterAuthorityQuery( RemoteEndpointId, FAuthorityQueryDelegate::CreateRaw(this, &FAuthoritySynchronizer_RemoteClient::HandleAuthorityQuery) ) )
17 Пустое тело функции.
```

<a id="sym-137712"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_RemoteClient::~FAuthoritySynchronizer_RemoteClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_RemoteClient.cpp, строка 19 · function

```
UE::MultiUserClient::Replication::FAuthoritySynchronizer_RemoteClient::~FAuthoritySynchronizer_RemoteClient()
```

Передаёт управление QueryService.UnregisterAuthorityQuery с аргументами QueryStreamHandle. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает QueryService.UnregisterAuthorityQuery(QueryStreamHandle)
```

<a id="sym-137713"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_RemoteClient::HasAnyAuthority

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_RemoteClient.cpp, строка 24 · function

```
bool UE::MultiUserClient::Replication::FAuthoritySynchronizer_RemoteClient::HasAnyAuthority() const
```

AST · строки 24–27

```
26 Возвращает !LastServerState.IsEmpty()
```

<a id="sym-137714"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_RemoteClient::HandleAuthorityQuery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_RemoteClient.cpp, строка 29 · function

```
void UE::MultiUserClient::Replication::FAuthoritySynchronizer_RemoteClient::HandleAuthorityQuery(const TArray<FConcertAuthorityClientInfo> & PerStreamAuthority)
```

AST · строки 29–42

```
31 Объявляет — TSet<FSoftObjectPath> OldServerState = MoveTemp(LastServerState);
32 Перебор — for (const FConcertAuthorityClientInfo& Info : PerStreamAuthority)
34   Вызывает LastServerState.Append(Info.AuthoredObjects)
37 Объявляет — const bool bAreEqual = OldServerState.Num() == LastServerState.Num() && LastServerState.Includes(OldServerState);
38 Если (!bAreEqual)
40   Вызывает OnServerStateChangedDelegate.Broadcast()
```

<a id="sym-137715"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_RemoteClient::FAuthoritySynchronizer_RemoteClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_RemoteClient.h, строка 22 · prototype

```
UE::MultiUserClient::Replication::FAuthoritySynchronizer_RemoteClient::FAuthoritySynchronizer_RemoteClient(const FGuid & RemoteEndpointId,FStreamAndAuthorityQueryService & InQueryService UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-137716"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_RemoteClient::HasAnyAuthority

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_RemoteClient.h, строка 26 · prototype

```
bool UE::MultiUserClient::Replication::FAuthoritySynchronizer_RemoteClient::HasAnyAuthority() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137713)

Комментарий исходника

```
~ Begin IClientAuthoritySynchronizer Interface
```

<a id="sym-137717"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_RemoteClient::HasAuthorityOver

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_RemoteClient.h, строка 27 · function

```
bool UE::MultiUserClient::Replication::FAuthoritySynchronizer_RemoteClient::HasAuthorityOver(const FSoftObjectPath & ObjectPath) const
```

Возвращает результат LastServerState.Contains с аргументами ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает LastServerState.Contains(ObjectPath)
```

<a id="sym-137718"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_RemoteClient::HandleAuthorityQuery

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/AuthoritySynchronizer_RemoteClient.h, строка 41 · prototype

```
void UE::MultiUserClient::Replication::FAuthoritySynchronizer_RemoteClient::HandleAuthorityQuery(const TArray<FConcertAuthorityClientInfo> & PerStreamAuthority)
```

[Разбор связанной реализации](symbols-0138.md#sym-137714)

<a id="sym-137719"></a>

## UE::MultiUserClient::Replication::IClientAuthoritySynchronizer::HasAnyAuthority

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/IClientAuthoritySynchronizer.h, строка 17 · prototype

```
bool UE::MultiUserClient::Replication::IClientAuthoritySynchronizer::HasAnyAuthority() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-137720"></a>

## UE::MultiUserClient::Replication::IClientAuthoritySynchronizer::HasAuthorityOver

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/IClientAuthoritySynchronizer.h, строка 20 · prototype

```
bool UE::MultiUserClient::Replication::IClientAuthoritySynchronizer::HasAuthorityOver(const FSoftObjectPath & ObjectPath) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-137721"></a>

## UE::MultiUserClient::Replication::IClientAuthoritySynchronizer::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/IClientAuthoritySynchronizer.h, строка 22 · prototype

```
UE::MultiUserClient::Replication::IClientAuthoritySynchronizer::DECLARE_MULTICAST_DELEGATE(FOnServerStateChanged)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnServerStateChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-137722"></a>

## UE::MultiUserClient::Replication::IClientAuthoritySynchronizer::OnServerAuthorityChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/IClientAuthoritySynchronizer.h, строка 24 · prototype

```
FOnServerStateChanged & UE::MultiUserClient::Replication::IClientAuthoritySynchronizer::OnServerAuthorityChanged()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-137723"></a>

## UE::MultiUserClient::Replication::IClientAuthoritySynchronizer::~IClientAuthoritySynchronizer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/IClientAuthoritySynchronizer.h, строка 26 · prototype

```
UE::MultiUserClient::Replication::IClientAuthoritySynchronizer::~IClientAuthoritySynchronizer()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-137724"></a>

## UE::MultiUserClient::Replication::FAuthoritySynchronizer_Base::OnServerAuthorityChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Authority/IClientAuthoritySynchronizer.h, строка 36 · function

```
FOnServerStateChanged & UE::MultiUserClient::Replication::FAuthoritySynchronizer_Base::OnServerAuthorityChanged()
```

Границы Ctags · строки 36–36

```
36 Возвращает OnServerStateChangedDelegate
```

<a id="sym-137725"></a>

## UE::MultiUserClient::Replication::ClientUtils::GetClientDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/ClientUtils.cpp, строка 12 · function

```
FString UE::MultiUserClient::Replication::ClientUtils::GetClientDisplayName(const IConcertClient & InLocalClientInstance,const FGuid & InClientEndpointId)
```

AST · строки 12–16

```
14 Объявляет — const TSharedPtr<IConcertClientSession> Session = InLocalClientInstance.GetCurrentSession();
15 Возвращает ensure(Session) ? GetClientDisplayName(*Session, InClientEndpointId) : FString{}
```

<a id="sym-137726"></a>

## UE::MultiUserClient::Replication::ClientUtils::GetClientDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/ClientUtils.cpp, строка 18 · function

```
FString UE::MultiUserClient::Replication::ClientUtils::GetClientDisplayName(const IConcertClientSession & InSession,const FGuid & InClientEndpointId)
```

AST · строки 18–34

```
20 Объявляет — const bool bIsLocalClient = InSession.GetSessionClientEndpointId() == InClientEndpointId;
21 Если (bIsLocalClient)
23   Возвращает ConcertSharedSlate::SClientName::GetDisplayText(InSession.GetLocalClientInfo(), bIsLocalClient).ToString()
26 Объявляет — FConcertSessionClientInfo ClientInfo;
27 Если (InSession.FindSessionClient(InClientEndpointId, ClientInfo))
29   Возвращает ConcertSharedSlate::SClientName::GetDisplayText(ClientInfo.ClientInfo, bIsLocalClient).ToString()
32 Вызывает ensureMsgf(false, TEXT("Bad args"))
33 Возвращает InClientEndpointId.ToString(EGuidFormats::DigitsWithHyphens)
```

<a id="sym-137727"></a>

## UE::MultiUserClient::Replication::ClientUtils::GetClientDisplayInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/ClientUtils.cpp, строка 36 · function

```
bool UE::MultiUserClient::Replication::ClientUtils::GetClientDisplayInfo(const IConcertClient & InLocalClientInstance,const FGuid & InClientEndpointId,FConcertClientInfo & OutClientInfo)
```

AST · строки 36–40

```
38 Объявляет — const TSharedPtr<IConcertClientSession> Session = InLocalClientInstance.GetCurrentSession();
39 Возвращает GetClientDisplayInfo(*Session, InClientEndpointId, OutClientInfo)
```

<a id="sym-137728"></a>

## UE::MultiUserClient::Replication::ClientUtils::GetClientDisplayInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/ClientUtils.cpp, строка 42 · function

```
bool UE::MultiUserClient::Replication::ClientUtils::GetClientDisplayInfo(const IConcertClientSession & InSession,const FGuid & InClientEndpointId,FConcertClientInfo & OutClientInfo)
```

AST · строки 42–59

```
44 Объявляет — const bool bIsLocalClient = InSession.GetSessionClientEndpointId() == InClientEndpointId;
45 Если (bIsLocalClient)
47   Записывает в OutClientInfo значение InSession.GetLocalClientInfo()
48   Возвращает true
51 Объявляет — FConcertSessionClientInfo ClientInfo;
52 Если (InSession.FindSessionClient(InClientEndpointId, ClientInfo))
54   Записывает в OutClientInfo значение MoveTemp(ClientInfo.ClientInfo)
55   Возвращает true
58 Возвращает false
```

<a id="sym-137729"></a>

## UE::MultiUserClient::Replication::ClientUtils::GetSortedClientList

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/ClientUtils.cpp, строка 61 · function

```
TArray<const FOnlineClient * > UE::MultiUserClient::Replication::ClientUtils::GetSortedClientList(const IConcertClient & InLocalClientInstance,const FOnlineClientManager & InReplicationManager)
```

AST · строки 61–64

```
63 Возвращает GetSortedClientList(*InLocalClientInstance.GetCurrentSession(), InReplicationManager)
```

<a id="sym-137730"></a>

## UE::MultiUserClient::Replication::ClientUtils::GetSortedClientList

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/ClientUtils.cpp, строка 66 · function

```
TArray<const FOnlineClient * > UE::MultiUserClient::Replication::ClientUtils::GetSortedClientList(const IConcertClientSession & InSession,const FOnlineClientManager & InReplicationManager)
```

AST · строки 66–91

```
68 Объявляет — TArray<const FOnlineClient*> Result;
69 Объявляет — TMap<const FOnlineClient*, FConcertClientInfo> ClientToDisplayInfo;
70 Перебор — for (const TNonNullPtr<const FRemoteClient> RemoteClient : InReplicationManager.GetRemoteClients())
72   Объявляет — FConcertClientInfo Info;
73   Если (GetClientDisplayInfo(InSession, RemoteClient->GetEndpointId(), Info))
75     Вызывает Result.Add(RemoteClient)
76     Вызывает ClientToDisplayInfo.Add(RemoteClient, MoveTemp(Info))
80 Вызывает Result.Sort([&ClientToDisplayInfo](const FOnlineClient& Left, const FOnlineClient& Right) { const FConcertClientInfo& LeftInfo = ClientToDisplayInfo[&Left]; const FConcertClientInfo& RightInfo = ClientToDisplayInfo[&Right]; const FText LeftDisplayName = ConcertSharedSlate::SClientName::GetDisplayText(LeftInfo); const FText RightDisplayName = ConcertSharedSlate::SClientName::GetDisplayText(RightInfo); return LeftDisplayName.ToString() <= RightDisplayName.ToString(); })
89 Вызывает Result.Insert(&InReplicationManager.GetLocalClient(), 0)
90 Возвращает Result
```

<a id="sym-137731"></a>

## UE::MultiUserClient::Replication::ClientUtils::GetSortedClientList::__anoncd089ef80102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/ClientUtils.cpp, строка 81 · function

```
UE::MultiUserClient::Replication::ClientUtils::GetSortedClientList::__anoncd089ef80102(const FOnlineClient& Left, const FOnlineClient& Right)
```

Лямбда AST · строки 81–87

```
80 Захват лямбды — [&ClientToDisplayInfo]
82 Объявляет — const FConcertClientInfo& LeftInfo = ClientToDisplayInfo[&Left];
83 Объявляет — const FConcertClientInfo& RightInfo = ClientToDisplayInfo[&Right];
84 Объявляет — const FText LeftDisplayName = ConcertSharedSlate::SClientName::GetDisplayText(LeftInfo);
85 Объявляет — const FText RightDisplayName = ConcertSharedSlate::SClientName::GetDisplayText(RightInfo);
86 Возвращает LeftDisplayName.ToString() <= RightDisplayName.ToString()
```

<a id="sym-137732"></a>

## UE::MultiUserClient::Replication::ClientUtils::GetClientDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/ClientUtils.h, строка 29 · prototype

```
FString UE::MultiUserClient::Replication::ClientUtils::GetClientDisplayName(const IConcertClient & InLocalClientInstance,const FGuid & InClientEndpointId)
```

[Разбор связанной реализации](symbols-0138.md#sym-137725)

Комментарий исходника

```
Gets the display name for a client. Appends (me) if the client is local.

@param InLocalClientInstance Used to look up client display info
@param InClientEndpointId The endpoint ID of the client whose name to get
@return The display name or empty
```

<a id="sym-137733"></a>

## UE::MultiUserClient::Replication::ClientUtils::GetClientDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/ClientUtils.h, строка 30 · prototype

```
FString UE::MultiUserClient::Replication::ClientUtils::GetClientDisplayName(const IConcertClientSession & InSession,const FGuid & InClientEndpointId)
```

[Разбор связанной реализации](symbols-0138.md#sym-137726)

<a id="sym-137734"></a>

## UE::MultiUserClient::Replication::ClientUtils::GetClientDisplayInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/ClientUtils.h, строка 40 · prototype

```
bool UE::MultiUserClient::Replication::ClientUtils::GetClientDisplayInfo(const IConcertClient & InLocalClientInstance,const FGuid & InClientEndpointId,FConcertClientInfo & OutClientInfo)
```

[Разбор связанной реализации](symbols-0138.md#sym-137727)

Комментарий исходника

```
Gets the display info for a given client

@param InLocalClientInstance Used to look up client display info
@param InClientEndpointId The endpoint ID of the client whose name to get
@param OutClientInfo The client display info to get
@return Whether OutClientInfo holds a value
```

<a id="sym-137735"></a>

## UE::MultiUserClient::Replication::ClientUtils::GetClientDisplayInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/ClientUtils.h, строка 41 · prototype

```
bool UE::MultiUserClient::Replication::ClientUtils::GetClientDisplayInfo(const IConcertClientSession & InSession,const FGuid & InClientEndpointId,FConcertClientInfo & OutClientInfo)
```

[Разбор связанной реализации](symbols-0138.md#sym-137728)

<a id="sym-137736"></a>

## UE::MultiUserClient::Replication::ClientUtils::GetSortedClientList

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/ClientUtils.h, строка 49 · prototype

```
TArray<const FOnlineClient * > UE::MultiUserClient::Replication::ClientUtils::GetSortedClientList(const IConcertClient & InLocalClientInstance,const FOnlineClientManager & InReplicationManager)
```

[Разбор связанной реализации](symbols-0138.md#sym-137729)

Комментарий исходника

```
Gets all replication clients in a sorted array. The local client will always be first and then come all remote clients sorted alphabetically.
@param InLocalClientInstance Used to look up client display info
@param InReplicationManager Used to obtain all clients
@return Sorted client array
```

<a id="sym-137737"></a>

## UE::MultiUserClient::Replication::ClientUtils::GetSortedClientList

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/ClientUtils.h, строка 50 · prototype

```
TArray<const FOnlineClient * > UE::MultiUserClient::Replication::ClientUtils::GetSortedClientList(const IConcertClientSession & InSession,const FOnlineClientManager & InReplicationManager)
```

[Разбор связанной реализации](symbols-0138.md#sym-137730)

<a id="sym-137738"></a>

## UE::MultiUserClient::Replication::FEndpointCache::UpdateEndpoints

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/EndpointCache.cpp, строка 10 · function

```
void UE::MultiUserClient::Replication::FEndpointCache::UpdateEndpoints(const IConcertClientWorkspace & Workspace)
```

AST · строки 10–22

```
12 Цикл с условием — while (NextFirstActivityToFetch < Workspace.GetLastActivityId())
14   Объявляет — constexpr int64 MaxToFetch = 1000;
15   Объявляет — TArray<FConcertSessionActivity> DummyActivities;
16   Объявляет — TMap<FGuid, FConcertClientInfo> NewEndpoints;
17   Вызывает Workspace.GetActivities(NextFirstActivityToFetch, MaxToFetch, NewEndpoints, DummyActivities)
18   Обновляет NextFirstActivityToFetch операцией += с DummyActivities.Num()
20   Вызывает MergeEndpointsWith(NewEndpoints)
```

<a id="sym-137739"></a>

## UE::MultiUserClient::Replication::FEndpointCache::FindClientIndexByEndpointId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/EndpointCache.cpp, строка 24 · function

```
int32 UE::MultiUserClient::Replication::FEndpointCache::FindClientIndexByEndpointId(const FGuid & EndpointId) const
```

AST · строки 24–30

```
26 Возвращает EndpointMetaData.IndexOfByPredicate([&EndpointId](const FClientMetaData& MetaData) { return MetaData.AssociatedEndpoints.Contains(EndpointId); })
```

<a id="sym-137740"></a>

## UE::MultiUserClient::Replication::FEndpointCache::FindClientIndexByEndpointId::__anonb91c36cf0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/EndpointCache.cpp, строка 27 · function

```
UE::MultiUserClient::Replication::FEndpointCache::FindClientIndexByEndpointId::__anonb91c36cf0102(const FClientMetaData& MetaData)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — [&EndpointId]
28 Возвращает MetaData.AssociatedEndpoints.Contains(EndpointId)
```

<a id="sym-137741"></a>

## UE::MultiUserClient::Replication::FEndpointCache::MergeEndpointsWith

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/EndpointCache.cpp, строка 32 · function

```
void UE::MultiUserClient::Replication::FEndpointCache::MergeEndpointsWith(const TMap<FGuid,FConcertClientInfo> & NewEndpoints)
```

AST · строки 32–68

```
34 Перебор — for (const TPair<FGuid, FConcertClientInfo>& NewEndpointPair : NewEndpoints)
36   Объявляет — const FGuid& EndpointId = NewEndpointPair.Key;
37   Объявляет — const FConcertClientInfo& EncounteredClientInfo = NewEndpointPair.Value;
41   Объявляет — const int32 EndpointIndex = KnownClients.IndexOfByPredicate([&EncounteredClientInfo](const FConcertClientInfo& ExistingClientInfo) { return ConcertSyncCore::Replication::AreLogicallySameClients(EncounteredClientInfo, ExistingClientInfo); });
45   Объявляет — const bool bAlreadyKnown = KnownClients.IsValidIndex(EndpointIndex);
46   Если (bAlreadyKnown)
48     Вызывает EndpointMetaData[EndpointIndex].AssociatedEndpoints.AddUnique(EndpointId)
49     Переходит к следующей итерации — continue;
52   Объявляет — const int32 MetaDataIndex = EndpointMetaData.IndexOfByPredicate([&](const FClientMetaData& MetaData) { return MetaData.GetLastKnownEndpointId() == EndpointId; });
56   Объявляет — const bool bIsNameChange = EndpointMetaData.IsValidIndex(MetaDataIndex);
57   Если (bIsNameChange)
59     Записывает в KnownClients[EndpointIndex] значение EncounteredClientInfo
60     Вызывает EndpointMetaData[EndpointIndex].AssociatedEndpoints.AddUnique(EndpointId)
62   Иначе
64     Вызывает KnownClients.Add(EncounteredClientInfo)
65     Вызывает EndpointMetaData.Emplace(NewEndpointPair.Key)
```

<a id="sym-137742"></a>

## UE::MultiUserClient::Replication::FEndpointCache::MergeEndpointsWith::__anonb91c36cf0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/EndpointCache.cpp, строка 42 · function

```
UE::MultiUserClient::Replication::FEndpointCache::MergeEndpointsWith::__anonb91c36cf0202(const FConcertClientInfo& ExistingClientInfo)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [&EncounteredClientInfo]
43 Возвращает ConcertSyncCore::Replication::AreLogicallySameClients(EncounteredClientInfo, ExistingClientInfo)
```

<a id="sym-137743"></a>

## UE::MultiUserClient::Replication::FEndpointCache::MergeEndpointsWith::__anonb91c36cf0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/EndpointCache.cpp, строка 53 · function

```
UE::MultiUserClient::Replication::FEndpointCache::MergeEndpointsWith::__anonb91c36cf0302(const FClientMetaData& MetaData)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [&]
54 Возвращает MetaData.GetLastKnownEndpointId() == EndpointId
```

<a id="sym-137744"></a>

## UE::MultiUserClient::Replication::FEndpointCache::UpdateEndpoints

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/EndpointCache.h, строка 20 · prototype

```
void UE::MultiUserClient::Replication::FEndpointCache::UpdateEndpoints(const IConcertClientWorkspace & Workspace)
```

[Разбор связанной реализации](symbols-0138.md#sym-137738)

Комментарий исходника

```
Updates the list of endpoints, if needed.
```

<a id="sym-137745"></a>

## UE::MultiUserClient::Replication::FEndpointCache::FindClientIndexByEndpointId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/EndpointCache.h, строка 23 · prototype

```
int32 UE::MultiUserClient::Replication::FEndpointCache::FindClientIndexByEndpointId(const FGuid & EndpointId) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137739)

Комментарий исходника

```
@return An index to GetKnownClients() if a client with EndpointId is known.
```

<a id="sym-137746"></a>

## UE::MultiUserClient::Replication::FEndpointCache::GetLastAssociatedEndpoint

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/EndpointCache.h, строка 26 · function

```
const FGuid & UE::MultiUserClient::Replication::FEndpointCache::GetLastAssociatedEndpoint(int32 Index) const
```

Границы Ctags · строки 26–26

```
26 Возвращает EndpointMetaData[Index].GetLastKnownEndpointId()
```

<a id="sym-137747"></a>

## UE::MultiUserClient::Replication::FEndpointCache::GetKnownClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/EndpointCache.h, строка 29 · function

```
const TArray<FConcertClientInfo> & UE::MultiUserClient::Replication::FEndpointCache::GetKnownClients() const
```

Границы Ctags · строки 29–29

```
29 Возвращает KnownClients
```

<a id="sym-137748"></a>

## UE::MultiUserClient::Replication::FEndpointCache::FClientMetaData::GetLastKnownEndpointId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/EndpointCache.h, строка 51 · function

```
const FGuid & UE::MultiUserClient::Replication::FEndpointCache::FClientMetaData::GetLastKnownEndpointId() const
```

Границы Ctags · строки 51–51

```
51 Возвращает AssociatedEndpoints[AssociatedEndpoints.Num() - 1]
```

<a id="sym-137749"></a>

## UE::MultiUserClient::Replication::FEndpointCache::FClientMetaData::FClientMetaData

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/EndpointCache.h, строка 53 · function

```
UE::MultiUserClient::Replication::FEndpointCache::FClientMetaData::FClientMetaData(const FGuid & LastKnownEndpointId)
```

AST · строки 53–55

```
54 Инициализирует — : AssociatedEndpoints({ LastKnownEndpointId })
55 Пустое тело функции.
```

<a id="sym-137750"></a>

## UE::MultiUserClient::Replication::FEndpointCache::MergeEndpointsWith

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/EndpointCache.h, строка 61 · prototype

```
void UE::MultiUserClient::Replication::FEndpointCache::MergeEndpointsWith(const TMap<FGuid,FConcertClientInfo> & NewEndpoints)
```

[Разбор связанной реализации](symbols-0138.md#sym-137741)

Комментарий исходника

```
Adds NewEndpoints to EndpointMetaData.
```

<a id="sym-137751"></a>

## UE::MultiUserClient::Replication::__anonc2c1e11c0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClient.cpp, строка 20 · function

```
UE::MultiUserClient::Replication::__anonc2c1e11c0102
```

Лямбда AST · строки 20–20

```
20 Захват лямбды — [this]
20 Возвращает &ContentPredictor.GetServerState()
```

<a id="sym-137752"></a>

## UE::MultiUserClient::Replication::FOfflineClient::FOfflineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClient.cpp, строка 9 · function

```
UE::MultiUserClient::Replication::FOfflineClient::FOfflineClient(IConcertClientWorkspace & InWorkspace,FConcertClientInfo InClientInfo,const FGuid & LastAssociatedEndpoint)
```

AST · строки 9–29

```
14 Инициализирует — : ClientInfo(MoveTemp(InClientInfo)) , LastAssociatedEndpoint(LastAssociatedEndpoint) , ContentPredictor(InWorkspace, ClientInfo) , StreamModel( ConcertSharedSlate::CreateReadOnlyStreamModel( TAttribute<const FConcertObjectReplicationMap*>::CreateLambda( [this]{ return &ContentPredictor.GetServerState(); } ) ) )
25 Вызывает ContentPredictor.OnPredictionChanged().AddLambda([this] { OnStreamPredictionChangedDelegate.Broadcast(); })
```

<a id="sym-137753"></a>

## UE::MultiUserClient::Replication::FOfflineClient::FOfflineClient::__anonc2c1e11c0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClient.cpp, строка 26 · function

```
UE::MultiUserClient::Replication::FOfflineClient::FOfflineClient::__anonc2c1e11c0202
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — [this]
27 Вызывает OnStreamPredictionChangedDelegate.Broadcast()
```

<a id="sym-137754"></a>

## UE::MultiUserClient::Replication::FOfflineClient::FOfflineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClient.h, строка 23 · prototype

```
UE::MultiUserClient::Replication::FOfflineClient::FOfflineClient(IConcertClientWorkspace & InWorkspace UE_LIFETIMEBOUND,FConcertClientInfo InClientInfo,const FGuid & LastAssociatedEndpoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-137755"></a>

## UE::MultiUserClient::Replication::FOfflineClient::GetClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClient.h, строка 29 · function

```
const FConcertClientInfo & UE::MultiUserClient::Replication::FOfflineClient::GetClientInfo() const
```

Границы Ctags · строки 29–29

```
29 Возвращает ClientInfo
```

<a id="sym-137756"></a>

## UE::MultiUserClient::Replication::FOfflineClient::GetLastAssociatedEndpoint

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClient.h, строка 30 · function

```
const FGuid & UE::MultiUserClient::Replication::FOfflineClient::GetLastAssociatedEndpoint() const
```

Границы Ctags · строки 30–30

```
30 Возвращает LastAssociatedEndpoint
```

<a id="sym-137757"></a>

## UE::MultiUserClient::Replication::FOfflineClient::GetPredictedStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClient.h, строка 31 · function

```
const FConcertBaseStreamInfo & UE::MultiUserClient::Replication::FOfflineClient::GetPredictedStream() const
```

Возвращает результат ContentPredictor.GetPredictedStream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 31–31

```
31 Возвращает ContentPredictor.GetPredictedStream()
```

<a id="sym-137758"></a>

## UE::MultiUserClient::Replication::FOfflineClient::GetStreamModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClient.h, строка 41 · function

```
TSharedRef<ConcertSharedSlate::IReplicationStreamModel> UE::MultiUserClient::Replication::FOfflineClient::GetStreamModel() const
```

AST · строки 41–41

```
41 Возвращает StreamModel
```

<a id="sym-137759"></a>

## UE::MultiUserClient::Replication::FOfflineClient::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClient.h, строка 43 · prototype

```
UE::MultiUserClient::Replication::FOfflineClient::DECLARE_MULTICAST_DELEGATE(FStreamPredictionChanged)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FStreamPredictionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-137760"></a>

## UE::MultiUserClient::Replication::FOfflineClient::OnStreamPredictionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClient.h, строка 45 · function

```
FStreamPredictionChanged & UE::MultiUserClient::Replication::FOfflineClient::OnStreamPredictionChanged()
```

Границы Ctags · строки 45–45

```
45 Возвращает OnStreamPredictionChangedDelegate
```

<a id="sym-137761"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::FOfflineClientManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.cpp, строка 13 · function

```
UE::MultiUserClient::Replication::FOfflineClientManager::FOfflineClientManager(IConcertSyncClient & ClientInstance,FOnlineClientManager & OnlineClientManager)
```

AST · строки 13–23

```
17 Инициализирует — : ClientInstance(ClientInstance) , OnlineClientManager(OnlineClientManager)
20 Вызывает ClientInstance.GetWorkspace()->OnActivityAddedOrUpdated().AddRaw(this, &FOfflineClientManager::OnActivityAddedOrProduced)
21 Вызывает OnlineClientManager.OnRemoteClientsChanged().AddRaw(this, &FOfflineClientManager::RefreshOfflineClients)
22 Вызывает RefreshOfflineClients()
```

<a id="sym-137762"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::~FOfflineClientManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.cpp, строка 25 · function

```
UE::MultiUserClient::Replication::FOfflineClientManager::~FOfflineClientManager()
```

AST · строки 25–29

```
27 Вызывает ClientInstance.GetWorkspace()->OnActivityAddedOrUpdated().RemoveAll(this)
28 Вызывает OnlineClientManager.OnRemoteClientsChanged().RemoveAll(this)
```

<a id="sym-137763"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::FindClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.cpp, строка 31 · function

```
const FOfflineClient * UE::MultiUserClient::Replication::FOfflineClientManager::FindClient(const FGuid & EndpointId) const
```

AST · строки 31–42

```
33 Объявляет — const int32 CacheIndex = EndpointCache.FindClientIndexByEndpointId(EndpointId);
34 Объявляет — const TArray<FConcertClientInfo>& KnownClients = EndpointCache.GetKnownClients();
35 Если (!KnownClients.IsValidIndex(CacheIndex))
37   Возвращает nullptr
40 Объявляет — const int32 ClientIndex = FindClientIndexByInfo(KnownClients[CacheIndex]);
41 Возвращает Clients.IsValidIndex(ClientIndex) ? Clients[ClientIndex].Get() : nullptr
```

<a id="sym-137764"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::FindClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.cpp, строка 44 · function

```
FOfflineClient * UE::MultiUserClient::Replication::FOfflineClientManager::FindClient(const FGuid & EndpointId)
```

AST · строки 44–49

```
46 Возвращает const_cast<FOfflineClient*>( const_cast<const FOfflineClientManager*>(this)->FindClient(EndpointId) )
```

<a id="sym-137765"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::OnActivityAddedOrProduced

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.cpp, строка 51 · function

```
void UE::MultiUserClient::Replication::FOfflineClientManager::OnActivityAddedOrProduced(const FConcertClientInfo &,const FConcertSyncActivity &,const FStructOnScope &)
```

AST · строки 51–56

```
53 Объявляет — const TSharedPtr<IConcertClientWorkspace> Workspace = ClientInstance.GetWorkspace();
54 Вызывает check(Workspace)
55 Вызывает EndpointCache.UpdateEndpoints(*Workspace)
```

<a id="sym-137766"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::RefreshOfflineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.cpp, строка 58 · function

```
void UE::MultiUserClient::Replication::FOfflineClientManager::RefreshOfflineClients()
```

AST · строки 58–69

```
60 Объявляет — const TSharedPtr<IConcertClientWorkspace> Workspace = ClientInstance.GetWorkspace();
61 Вызывает check(Workspace)
62 Вызывает EndpointCache.UpdateEndpoints(*Workspace)
64 Объявляет — const bool bChanged = UpdateClientList(*Workspace);
65 Если (bChanged)
67   Вызывает OnClientsChangedDelegate.Broadcast()
```

<a id="sym-137767"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::UpdateClientList

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.cpp, строка 71 · function

```
bool UE::MultiUserClient::Replication::FOfflineClientManager::UpdateClientList(IConcertClientWorkspace & Workspace)
```

AST · строки 71–105

```
73 Объявляет — bool bChanged = false;
74 Объявляет — const TArray<FConcertClientInfo>& KnownClients = EndpointCache.GetKnownClients();
75 Цикл — for (int32 i = 0; i < KnownClients.Num(); ++i)
77   Объявляет — const FConcertClientInfo& KnownEndpointInfo = KnownClients[i];
78   Если (IsClientOnline(KnownEndpointInfo))
80     Объявляет — const int32 Index = FindClientIndexByInfo(KnownEndpointInfo);
81     Если (Clients.IsValidIndex(Index))
83       Записывает в bChanged значение true
85       Объявляет — TUniquePtr<FOfflineClient>& OfflineClient = Clients[Index];
86       Вызывает OnPreClientRemovedDelegate.Broadcast(*OfflineClient.Get())
88       Вызывает Clients.RemoveAt(Index)
91   Иначе
93     Записывает в bChanged значение true
95     Объявляет — const FGuid LastId = EndpointCache.GetLastAssociatedEndpoint(i);
96     Объявляет — const int32 AddedIndex = Clients.Emplace( MakeUnique<FOfflineClient>(Workspace, KnownEndpointInfo, LastId) );
99     Объявляет — FOfflineClient& Client = *Clients[AddedIndex].Get();
100     Вызывает Client.OnStreamPredictionChanged().AddLambda([this, &Client]{ OnClientContentChangedDelegate.Broadcast(Client); })
101     Вызывает OnPostClientAddedDelegate.Broadcast(Client)
104 Возвращает bChanged
```

<a id="sym-137768"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::UpdateClientList::__anonfcafcf170102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.cpp, строка 100 · function

```
UE::MultiUserClient::Replication::FOfflineClientManager::UpdateClientList::__anonfcafcf170102
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [this, &Client]
100 Вызывает OnClientContentChangedDelegate.Broadcast(Client)
```

<a id="sym-137769"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::IsClientOnline

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.cpp, строка 107 · function

```
bool UE::MultiUserClient::Replication::FOfflineClientManager::IsClientOnline(const FConcertClientInfo & QueryClientInfo) const
```

AST · строки 107–118

```
109 Объявляет — bool bIsOnline = false;
110 Вызывает OnlineClientManager.ForEachClient([this, &QueryClientInfo, &bIsOnline](const FOnlineClient& Client) { FConcertClientInfo ClientInfo; const bool bGotInfo = ClientUtils::GetClientDisplayInfo(*ClientInstance.GetConcertClient(), Client.GetEndpointId(), ClientInfo); bIsOnline = bGotInfo && ConcertSyncCore::Replication::AreLogicallySameClients(QueryClientInfo, ClientInfo); return bIsOnline ? EBreakBehavior::Break : EBreakBehavior::Continue; })
117 Возвращает bIsOnline
```

<a id="sym-137770"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::IsClientOnline::__anonfcafcf170202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.cpp, строка 111 · function

```
UE::MultiUserClient::Replication::FOfflineClientManager::IsClientOnline::__anonfcafcf170202(const FOnlineClient& Client)
```

Лямбда AST · строки 111–116

```
110 Захват лямбды — [this, &QueryClientInfo, &bIsOnline]
112 Объявляет — FConcertClientInfo ClientInfo;
113 Объявляет — const bool bGotInfo = ClientUtils::GetClientDisplayInfo(*ClientInstance.GetConcertClient(), Client.GetEndpointId(), ClientInfo);
114 Записывает в bIsOnline значение bGotInfo && ConcertSyncCore::Replication::AreLogicallySameClients(QueryClientInfo, ClientInfo)
115 Возвращает bIsOnline ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-137771"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::FindClientIndexByInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.cpp, строка 120 · function

```
int32 UE::MultiUserClient::Replication::FOfflineClientManager::FindClientIndexByInfo(const FConcertClientInfo & KnownEndpointInfo) const
```

AST · строки 120–126

```
122 Возвращает Clients.IndexOfByPredicate([&KnownEndpointInfo](const TUniquePtr<FOfflineClient>& OfflineClient) { return ConcertSyncCore::Replication::AreLogicallySameClients(OfflineClient->GetClientInfo(), KnownEndpointInfo); })
```

<a id="sym-137772"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::FindClientIndexByInfo::__anonfcafcf170302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.cpp, строка 123 · function

```
UE::MultiUserClient::Replication::FOfflineClientManager::FindClientIndexByInfo::__anonfcafcf170302(const TUniquePtr<FOfflineClient>& OfflineClient)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [&KnownEndpointInfo]
124 Возвращает ConcertSyncCore::Replication::AreLogicallySameClients(OfflineClient->GetClientInfo(), KnownEndpointInfo)
```

<a id="sym-137773"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::FOfflineClientManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 38 · prototype

```
UE::MultiUserClient::Replication::FOfflineClientManager::FOfflineClientManager(IConcertSyncClient & ClientInstance UE_LIFETIMEBOUND,FOnlineClientManager & OnlineClientManager UE_LIFETIMEBOUND)
```

Комментарий исходника

```
@param ClientInstance Used to obtain disconnected endpoint info from the server. The caller ensures it outlives the new object.
@param OnlineClientManager Used to determine whether a client should be considered offline. The caller ensures it outlives the new object.
```

<a id="sym-137774"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::~FOfflineClientManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 42 · prototype

```
UE::MultiUserClient::Replication::FOfflineClientManager::~FOfflineClientManager()
```

[Разбор связанной реализации](symbols-0138.md#sym-137762)

<a id="sym-137775"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::FindClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 45 · prototype

```
const FOfflineClient * UE::MultiUserClient::Replication::FOfflineClientManager::FindClient(const FGuid & EndpointId) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137763)

Комментарий исходника

```
@return The offline client that was associated with this endpoint ID.
```

<a id="sym-137776"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::FindClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 47 · prototype

```
FOfflineClient * UE::MultiUserClient::Replication::FOfflineClientManager::FindClient(const FGuid & EndpointId)
```

[Разбор связанной реализации](symbols-0138.md#sym-137764)

Комментарий исходника

```
@return The offline client that was associated with this endpoint ID.
```

<a id="sym-137777"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::ForEachClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 51 · prototype

```
requires std::is_invocable_r_v<EBreakBehavior,TLambda,FOfflineClient &> void UE::MultiUserClient::Replication::FOfflineClientManager::ForEachClient(TLambda && Consumer) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137789)

Комментарий исходника

```
Iterates through every offline client.
```

<a id="sym-137778"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 53 · prototype

```
UE::MultiUserClient::Replication::FOfflineClientManager::DECLARE_MULTICAST_DELEGATE(FOfflineClientsChanged)
```

Явное объявление · строки 53–53

```
Объявляет многоадресный делегат. Аргументы объявления — (FOfflineClientsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-137779"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::OnClientsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 55 · function

```
FOfflineClientsChanged & UE::MultiUserClient::Replication::FOfflineClientManager::OnClientsChanged()
```

Границы Ctags · строки 55–55

```
55 Возвращает OnClientsChangedDelegate
```

<a id="sym-137780"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 57 · prototype

```
UE::MultiUserClient::Replication::FOfflineClientManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOfflineClientDelegate,FOfflineClient &)
```

Явное объявление · строки 57–57

```
Объявляет многоадресный делегат. Аргументы объявления — (FOfflineClientDelegate,FOfflineClient &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-137781"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::OnPostClientAdded

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 59 · function

```
FOfflineClientDelegate & UE::MultiUserClient::Replication::FOfflineClientManager::OnPostClientAdded()
```

Границы Ctags · строки 59–59

```
59 Возвращает OnPostClientAddedDelegate
```

<a id="sym-137782"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::OnPreClientRemoved

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 61 · function

```
FOfflineClientDelegate & UE::MultiUserClient::Replication::FOfflineClientManager::OnPreClientRemoved()
```

Границы Ctags · строки 61–61

```
61 Возвращает OnPreClientRemovedDelegate
```

<a id="sym-137783"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::OnClientContentChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 63 · function

```
FOfflineClientDelegate & UE::MultiUserClient::Replication::FOfflineClientManager::OnClientContentChanged()
```

Границы Ctags · строки 63–63

```
63 Возвращает OnClientContentChangedDelegate
```

<a id="sym-137784"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::OnActivityAddedOrProduced

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 88 · prototype

```
void UE::MultiUserClient::Replication::FOfflineClientManager::OnActivityAddedOrProduced(const FConcertClientInfo &,const FConcertSyncActivity &,const FStructOnScope &)
```

[Разбор связанной реализации](symbols-0138.md#sym-137765)

Комментарий исходника

```
Updates the list of known endpoints in response to an activity being added.
```

<a id="sym-137785"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::RefreshOfflineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 91 · prototype

```
void UE::MultiUserClient::Replication::FOfflineClientManager::RefreshOfflineClients()
```

[Разбор связанной реализации](symbols-0138.md#sym-137766)

Комментарий исходника

```
Refreshes Clients based on which clients are online.
```

<a id="sym-137786"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::UpdateClientList

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 93 · prototype

```
bool UE::MultiUserClient::Replication::FOfflineClientManager::UpdateClientList(IConcertClientWorkspace & Workspace)
```

[Разбор связанной реализации](symbols-0138.md#sym-137767)

Комментарий исходника

```
Iterates through EndpointCache and updates Clients.
```

<a id="sym-137787"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::IsClientOnline

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 95 · prototype

```
bool UE::MultiUserClient::Replication::FOfflineClientManager::IsClientOnline(const FConcertClientInfo & QueryClientInfo) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137769)

Комментарий исходника

```
@return Whether a client with the given info is online.
```

<a id="sym-137788"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::FindClientIndexByInfo

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 98 · prototype

```
int32 UE::MultiUserClient::Replication::FOfflineClientManager::FindClientIndexByInfo(const FConcertClientInfo & ClientInfo) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137771)

Комментарий исходника

```
@return Index to Clients that matches ClientInfo.
```

<a id="sym-137789"></a>

## UE::MultiUserClient::Replication::FOfflineClientManager::ForEachClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/OfflineClientManager.h, строка 102 · function

```
requires std::is_invocable_r_v<EBreakBehavior,TLambda,FOfflineClient &> void UE::MultiUserClient::Replication::FOfflineClientManager::ForEachClient(TLambda && Consumer) const
```

AST · строки 102–111

```
104 Перебор — for (const TUniquePtr<FOfflineClient>& ClientPtr : Clients)
106   Если (Consumer(*ClientPtr) == EBreakBehavior::Break)
108     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-137790"></a>

## UE::MultiUserClient::Replication::Private::ExtractMultiUserContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.cpp, строка 16 · function

```
void UE::MultiUserClient::Replication::Private::ExtractMultiUserContent(const TArray<FConcertBaseStreamInfo> & Streams,const TArray<FConcertObjectInStreamID> & Authority,FConcertBaseStreamInfo & OutPredictedStream,TSet<FSoftObjectPath> & OutPredictedAuthority)
```

AST · строки 16–39

```
24 Объявляет — const FConcertBaseStreamInfo* MultiUserStream = Streams.FindByPredicate([](const FConcertBaseStreamInfo& Stream) { return Stream.Identifier == MultiUserStreamID; });
28 Если (!MultiUserStream)
30   Завершает вызов без значения
33 Записывает в OutPredictedStream значение *MultiUserStream
35 Вызывает Algo::TransformIf(Authority, OutPredictedAuthority, [](const FConcertObjectInStreamID& ObjectInStreamID) { return ObjectInStreamID.StreamId == MultiUserStreamID; }, [](const FConcertObjectInStreamID& ObjectInStreamID) { return ObjectInStreamID.Object; } )
```

<a id="sym-137791"></a>

## UE::MultiUserClient::Replication::Private::ExtractMultiUserContent::__anona40bc8950102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.cpp, строка 25 · function

```
UE::MultiUserClient::Replication::Private::ExtractMultiUserContent::__anona40bc8950102(const FConcertBaseStreamInfo& Stream)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — []
26 Возвращает Stream.Identifier == MultiUserStreamID
```

<a id="sym-137792"></a>

## UE::MultiUserClient::Replication::Private::ExtractMultiUserContent::__anona40bc8950202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.cpp, строка 36 · function

```
UE::MultiUserClient::Replication::Private::ExtractMultiUserContent::__anona40bc8950202(const FConcertObjectInStreamID& ObjectInStreamID)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — []
36 Возвращает ObjectInStreamID.StreamId == MultiUserStreamID
```

<a id="sym-137793"></a>

## UE::MultiUserClient::Replication::Private::ExtractMultiUserContent::__anona40bc8950302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.cpp, строка 37 · function

```
UE::MultiUserClient::Replication::Private::ExtractMultiUserContent::__anona40bc8950302(const FConcertObjectInStreamID& ObjectInStreamID)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — []
37 Возвращает ObjectInStreamID.Object
```

<a id="sym-137794"></a>

## UE::MultiUserClient::Replication::Private::AnalyzeActivityHistory

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.cpp, строка 41 · function

```
void UE::MultiUserClient::Replication::Private::AnalyzeActivityHistory(const IConcertClientWorkspace & Workspace,const FConcertClientInfo & ClientInfo,FConcertBaseStreamInfo & OutPredictedStream,TSet<FSoftObjectPath> & OutPredictedAuthority)
```

AST · строки 41–57

```
48 Объявляет — TArray<FConcertBaseStreamInfo> Streams;
49 Объявляет — TArray<FConcertObjectInStreamID> Authority;
50 Объявляет — const TOptional<int64> FoundActivity = ConcertSyncClient::Replication::IncrementalBacktrackActivityHistoryForActivityThatSetsContent( Workspace, ClientInfo, Streams, Authority );
53 Если (FoundActivity.IsSet())
55   Вызывает ExtractMultiUserContent(Streams, Authority, OutPredictedStream, OutPredictedAuthority)
```

<a id="sym-137795"></a>

## UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::FRejoinStreamAndAuthorityPredictor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.cpp, строка 60 · function

```
UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::FRejoinStreamAndAuthorityPredictor(IConcertClientWorkspace & InWorkspace,FConcertClientInfo InClientInfo)
```

AST · строки 60–71

```
61 Инициализирует — : Workspace(InWorkspace) , ClientInfo(MoveTemp(InClientInfo)) , PredictedStream({ .Identifier = MultiUserStreamID })
68 Вызывает Workspace.OnActivityAddedOrUpdated().AddRaw(this, &FRejoinStreamAndAuthorityPredictor::OnActivityAddedOrUpdated)
70 Вызывает AnalyzeHistory()
```

<a id="sym-137796"></a>

## UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::~FRejoinStreamAndAuthorityPredictor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.cpp, строка 73 · function

```
UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::~FRejoinStreamAndAuthorityPredictor()
```

AST · строки 73–76

```
75 Вызывает Workspace.OnActivityAddedOrUpdated().RemoveAll(this)
```

<a id="sym-137797"></a>

## UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::OnActivityAddedOrUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.cpp, строка 78 · function

```
void UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::OnActivityAddedOrUpdated(const FConcertClientInfo & ActivityClientInfo,const FConcertSyncActivity & Activity,const FStructOnScope & Summary)
```

AST · строки 78–89

```
84 Если (ConcertSyncCore::Replication::AreLogicallySameClients(ClientInfo, ActivityClientInfo) && Activity.EventType == EConcertSyncActivityEventType::Replication)
87   Вызывает AnalyzeHistory()
```

<a id="sym-137798"></a>

## UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::AnalyzeHistory

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.cpp, строка 91 · function

```
void UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::AnalyzeHistory()
```

AST · строки 91–101

```
93 Объявляет — FConcertBaseStreamInfo Prediction;
94 Вызывает Private::AnalyzeActivityHistory(Workspace, ClientInfo, Prediction, PredictedAuthority)
96 Если (Prediction != PredictedStream)
98   Записывает в PredictedStream значение MoveTemp(Prediction)
99   Вызывает OnPredictionChangedDelegate.Broadcast()
```

<a id="sym-137799"></a>

## UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::FRejoinStreamAndAuthorityPredictor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.h, строка 31 · prototype

```
UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::FRejoinStreamAndAuthorityPredictor(IConcertClientWorkspace & InWorkspace UE_LIFETIMEBOUND,FConcertClientInfo InClientInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-137800"></a>

## UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::~FRejoinStreamAndAuthorityPredictor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.h, строка 32 · prototype

```
UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::~FRejoinStreamAndAuthorityPredictor()
```

[Разбор связанной реализации](symbols-0138.md#sym-137796)

<a id="sym-137801"></a>

## UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::GetPredictedStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.h, строка 34 · function

```
const FConcertBaseStreamInfo & UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::GetPredictedStream() const
```

Границы Ctags · строки 34–34

```
34 Возвращает PredictedStream
```

<a id="sym-137802"></a>

## UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::GetStreamId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.h, строка 37 · function

```
FGuid UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::GetStreamId() const
```

AST · строки 37–37

```
37 Возвращает MultiUserStreamID
```

<a id="sym-137803"></a>

## UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::GetServerState

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.h, строка 38 · function

```
const FConcertObjectReplicationMap & UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::GetServerState() const
```

Границы Ctags · строки 38–38

```
38 Возвращает PredictedStream.ReplicationMap
```

<a id="sym-137804"></a>

## UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::GetFrequencySettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.h, строка 39 · function

```
const FConcertStreamFrequencySettings & UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::GetFrequencySettings() const
```

Границы Ctags · строки 39–39

```
39 Возвращает PredictedStream.FrequencySettings
```

<a id="sym-137805"></a>

## UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::HasAnyAuthority

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.h, строка 43 · function

```
bool UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::HasAnyAuthority() const
```

AST · строки 43–43

```
43 Возвращает !PredictedAuthority.IsEmpty()
```

<a id="sym-137806"></a>

## UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::HasAuthorityOver

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.h, строка 44 · function

```
bool UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::HasAuthorityOver(const FSoftObjectPath & ObjectPath) const
```

Возвращает результат PredictedAuthority.Contains с аргументами ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает PredictedAuthority.Contains(ObjectPath)
```

<a id="sym-137807"></a>

## UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::OnPredictionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.h, строка 48 · function

```
FSimpleMulticastDelegate & UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::OnPredictionChanged()
```

Границы Ctags · строки 48–48

```
48 Возвращает OnPredictionChangedDelegate
```

<a id="sym-137808"></a>

## UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::OnActivityAddedOrUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.h, строка 66 · prototype

```
void UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::OnActivityAddedOrUpdated(const FConcertClientInfo & ActivityClientInfo,const FConcertSyncActivity & Activity,const FStructOnScope & Summary)
```

[Разбор связанной реализации](symbols-0138.md#sym-137797)

Комментарий исходника

```
Refreshes the prediction state if a new leave replication event is produced.
```

<a id="sym-137809"></a>

## UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::AnalyzeHistory

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Offline/RejoinStreamAndAuthorityPredictor.h, строка 71 · prototype

```
void UE::MultiUserClient::Replication::FRejoinStreamAndAuthorityPredictor::AnalyzeHistory()
```

[Разбор связанной реализации](symbols-0138.md#sym-137798)

Комментарий исходника

```
Refreshes PredicatedStream.
```

<a id="sym-137810"></a>

## UE::MultiUserClient::Replication::FLocalClient::FLocalClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/LocalClient.cpp, строка 11 · function

```
UE::MultiUserClient::Replication::FLocalClient::FLocalClient(FReplicationDiscoveryContainer & InDiscoveryContainer,FGlobalAuthorityCache & InAuthorityCache,UMultiUserReplicationStream & InClientStreamContent,TUniquePtr<IClientStreamSynchronizer> InStreamSynchronizer,TSharedRef<IConcertSyncClient> InClient)
```

AST · строки 11–27

```
18 Инициализирует — : FOnlineClient( InClient->GetConcertClient()->GetCurrentSession()->GetSessionClientEndpointId(), InDiscoveryContainer, InAuthorityCache, InClientStreamContent, MoveTemp(InStreamSynchronizer), MakeUnique<FAuthoritySynchronizer_LocalClient>(InClient), MakeUnique<FSubmissionWorkflow_LocalClient>(MoveTemp(InClient))) , RemoteSubmissionListener(InClient->GetConcertClient()->GetCurrentSession().ToSharedRef(), GetStreamSynchronizer(), GetSubmissionQueue())
27 Пустое тело функции.
```

<a id="sym-137811"></a>

## UE::MultiUserClient::Replication::FLocalClient::FLocalClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/LocalClient.h, строка 24 · prototype

```
UE::MultiUserClient::Replication::FLocalClient::FLocalClient(FReplicationDiscoveryContainer & InDiscoveryContainer,FGlobalAuthorityCache & InAuthorityCache,UMultiUserReplicationStream & InClientStreamContent,TUniquePtr<IClientStreamSynchronizer> InStreamSynchronizer,TSharedRef<IConcertSyncClient> InClient)
```

[Разбор связанной реализации](symbols-0138.md#sym-137810)

Комментарий исходника

```
@param InDiscoveryContainer Used for auto-discovering properties added to this client's stream. The caller ensures it outlives the constructed instance.
@param InAuthorityCache Caches authority state of all clients. Passed to subsystems. The caller ensures it outlives the constructed instance.
@param InClientStreamContent Object that this client's stream changes are to be written into. The caller ensures it outlives the constructed instance.
@param InStreamSynchronizer Implementation for obtaining stream registered on server. The constructed instance takes ownership.
@param InClient The local editor's running client. Passed to subsystems so they can send messages to the current session. Keeps strong reference.
```

<a id="sym-137812"></a>

## UE::MultiUserClient::Replication::__anon08b3c7e00102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.cpp, строка 35 · function

```
UE::MultiUserClient::Replication::__anon08b3c7e00102()
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — [this]
35 Возвращает &StreamSynchronizer->GetServerState()
```

<a id="sym-137813"></a>

## UE::MultiUserClient::Replication::__anon08b3c7e00202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.cpp, строка 50 · function

```
UE::MultiUserClient::Replication::__anon08b3c7e00202()
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — [this]
50 Вызывает GetClientStreamObject()->Modify()
```

<a id="sym-137814"></a>

## UE::MultiUserClient::Replication::FOnlineClient::FOnlineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.cpp, строка 18 · function

```
UE::MultiUserClient::Replication::FOnlineClient::FOnlineClient(const FGuid & EndpointId,FReplicationDiscoveryContainer & InDiscoveryContainer,FGlobalAuthorityCache & InAuthorityCache,UMultiUserReplicationStream & InClientStreamContent,TUniquePtr<IClientStreamSynchronizer> InStreamSynchronizer,TUniquePtr<IClientAuthoritySynchronizer> InAuthoritySynchronizer,TUniquePtr<ISubmissionWorkflow> InSubmissionWorkflow)
```

AST · строки 18–69

```
27 Инициализирует — : EndpointId(EndpointId) , ClientStreamContent(&InClientStreamContent) , StreamSynchronizer(MoveTemp(InStreamSynchronizer)) , AuthoritySynchronizer(MoveTemp(InAuthoritySynchronizer)) , SubmissionWorkflow(MoveTemp(InSubmissionWorkflow)) , SubmissionQueue(*SubmissionWorkflow) , ExternalRequestHandler( StreamSynchronizer->GetStreamId(), FGetStreamContent::CreateLambda([this](){ return &StreamSynchronizer->GetServerState(); }), SubmissionQueue ) , StreamExtender(MakeShared<FMultiUserStreamExtender>(EndpointId, InDiscoveryContainer)) , LocalClientEditModel( // Transact ClientContentStorage ConcertClientSharedSlate::CreateTransactionalStreamModel( // Read & write the stream data in ClientContentStorage CreateBaseStreamModel(GetClientStreamObject()->MakeReplicationMapGetterAttribute(), StreamExtender), *GetClientStreamObject() ) ) , LocalClientStreamDiffer( GetStreamSynchronizer(), GetClientStreamObject()->MakeReplicationMapGetterAttribute(), FStreamChangeTracker::FOnModifyReplicationMap::CreateLambda([this](){ GetClientStreamObject()->Modify(); }) ) , LocalAuthorityDiffer(EndpointId, *AuthoritySynchronizer, InAuthorityCache) , LocalFrequencyChangeTracker(*StreamSynchronizer) , ChangeRequestBuilder(EndpointId, InAuthorityCache, *StreamSynchronizer, LocalClientStreamDiffer, LocalAuthorityDiffer, LocalFrequencyChangeTracker) , AutoSubmissionPolicy(SubmissionQueue, ChangeRequestBuilder, LocalClientEditModel.Get(), LocalAuthorityDiffer, LocalFrequencyChangeTracker) , LevelModificationHandler(GetClientEditModel().Get())
58 Вызывает LocalClientEditModel->OnObjectsChanged().AddRaw(this, &FOnlineClient::OnObjectsChanged)
59 Вызывает LocalClientEditModel->OnPropertiesChanged().AddRaw(this, &FOnlineClient::OnPropertiesChanged)
60 Вызывает LocalAuthorityDiffer.OnChangedOwnedObjects().AddRaw(this, &FOnlineClient::DeferOnModelChanged)
62 Вызывает SubmissionWorkflow->OnAuthorityRequestCompleted_AnyThread().AddRaw(this, &FOnlineClient::OnAuthoritySubmissionCompleted)
63 Вызывает StreamSynchronizer->OnServerStreamChanged().AddRaw(this, &FOnlineClient::OnServerStateChanged)
65 Вызывает LevelModificationHandler.OnHierarchyNeedsRefresh().AddLambda([this]() { OnHierarchyNeedsRefreshDelegate.Broadcast(); })
```

<a id="sym-137815"></a>

## UE::MultiUserClient::Replication::FOnlineClient::FOnlineClient::__anon08b3c7e00302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.cpp, строка 66 · function

```
UE::MultiUserClient::Replication::FOnlineClient::FOnlineClient::__anon08b3c7e00302()
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [this]
67 Вызывает OnHierarchyNeedsRefreshDelegate.Broadcast()
```

<a id="sym-137816"></a>

## UE::MultiUserClient::Replication::FOnlineClient::~FOnlineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.cpp, строка 71 · function

```
UE::MultiUserClient::Replication::FOnlineClient::~FOnlineClient()
```

Передаёт управление FCoreDelegates::OnEndFrame.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
```

<a id="sym-137817"></a>

## UE::MultiUserClient::Replication::FOnlineClient::AllowsEditing

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.cpp, строка 76 · function

```
bool UE::MultiUserClient::Replication::FOnlineClient::AllowsEditing() const
```

AST · строки 76–79

```
78 Возвращает CanEverSubmit(SubmissionWorkflow->GetUploadability())
```

<a id="sym-137818"></a>

## UE::MultiUserClient::Replication::FOnlineClient::OnObjectsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.cpp, строка 81 · function

```
void UE::MultiUserClient::Replication::FOnlineClient::OnObjectsChanged(TConstArrayView<UObject * > AddedObjects,TConstArrayView<FSoftObjectPath> RemovedObjects,ConcertSharedSlate::EReplicatedObjectChangeReason ReplicatedObjectChangeReason)
```

Передаёт управление DeferOnModelChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–88

```
87 Вызывает DeferOnModelChanged()
```

<a id="sym-137819"></a>

## UE::MultiUserClient::Replication::FOnlineClient::OnPropertiesChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.cpp, строка 90 · function

```
void UE::MultiUserClient::Replication::FOnlineClient::OnPropertiesChanged()
```

Передаёт управление DeferOnModelChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает DeferOnModelChanged()
```

<a id="sym-137820"></a>

## UE::MultiUserClient::Replication::FOnlineClient::OnServerStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.cpp, строка 95 · function

```
void UE::MultiUserClient::Replication::FOnlineClient::OnServerStateChanged()
```

AST · строки 95–122

```
100 Объявляет — TSet<FSoftObjectPath> StagedObjects;
101 Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& Pair : GetClientStreamObject()->ReplicationMap.ReplicatedObjects)
103   Если (Pair.Value.PropertySelection.ReplicatedProperties.IsEmpty())
105     Вызывает StagedObjects.Add(Pair.Key)
110 Записывает в GetClientStreamObject()->ReplicationMap значение GetStreamSynchronizer().GetServerState()
112 Перебор — for (const FSoftObjectPath& StagedObject : StagedObjects)
114   Если (const UObject* Object = StagedObject.ResolveObject())
116     Записывает в GetClientStreamObject()->ReplicationMap.ReplicatedObjects.Add(StagedObject) значение FConcertReplicatedObjectInfo::Make(*Object)
121 Вызывает DeferOnModelChanged()
```

<a id="sym-137821"></a>

## UE::MultiUserClient::Replication::FOnlineClient::DeferOnModelChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.cpp, строка 124 · function

```
void UE::MultiUserClient::Replication::FOnlineClient::DeferOnModelChanged()
```

AST · строки 124–131

```
126 Если (!bHasDeferredDataChanges)
128   Записывает в bHasDeferredDataChanges значение true
129   Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FOnlineClient::ProcessOnModelChanged)
```

<a id="sym-137822"></a>

## UE::MultiUserClient::Replication::FOnlineClient::ProcessOnModelChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.cpp, строка 133 · function

```
void UE::MultiUserClient::Replication::FOnlineClient::ProcessOnModelChanged()
```

AST · строки 133–158

```
135 Вызывает check(bHasDeferredDataChanges)
136 Записывает в bHasDeferredDataChanges значение false
137 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
141 Вызывает LocalClientStreamDiffer.RefreshChangesCache()
142 Объявляет — const TArray<UObject*> AddedObjects = DetermineAddedObjects();
145 Объявляет — TArray<FSoftObjectPath> ObjectPaths;
146 Вызывает Algo::Transform(AddedObjects, ObjectPaths, [](UObject* Object){ return FSoftObjectPath(Object); })
147 Вызывает LocalAuthorityDiffer.SetAuthorityIfAllowed(ObjectPaths, true)
150 Вызывает LocalAuthorityDiffer.RefreshChanges()
153 Вызывает ApplyDefaultFrequencySettings(AddedObjects)
156 Вызывает OnModelChangedDelegate.Broadcast()
157 Вызывает AutoSubmissionPolicy.ProcessAccumulatedChangesAndSubmit()
```

<a id="sym-137823"></a>

## UE::MultiUserClient::Replication::FOnlineClient::ProcessOnModelChanged::__anon08b3c7e00402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.cpp, строка 146 · function

```
UE::MultiUserClient::Replication::FOnlineClient::ProcessOnModelChanged::__anon08b3c7e00402(UObject* Object)
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — []
146 Возвращает FSoftObjectPath(Object)
```

<a id="sym-137824"></a>

## UE::MultiUserClient::Replication::FOnlineClient::DetermineAddedObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.cpp, строка 160 · function

```
TArray<UObject * > UE::MultiUserClient::Replication::FOnlineClient::DetermineAddedObjects() const
```

AST · строки 160–178

```
162 Объявляет — TArray<UObject*> AddedObjects;
164 Объявляет — const FGuid MultiUserStreamId = StreamSynchronizer->GetStreamId();
165 Объявляет — const FConcertObjectReplicationMap& CurrentState = StreamSynchronizer->GetServerState();
166 Перебор — for (const TPair<FConcertObjectInStreamID, FConcertReplication_ChangeStream_PutObject>& Pair : LocalClientStreamDiffer.GetCachedDeltaChange().ObjectsToPut)
168   Объявляет — const FSoftObjectPath& ObjectPath = Pair.Key.Object;
169   Объявляет — const bool bIsNew = Pair.Key.StreamId == MultiUserStreamId && !CurrentState.ReplicatedObjects.Contains(ObjectPath);
170   Объявляет — UObject* Object = bIsNew ? ObjectPath.ResolveObject() : nullptr;
171   Если (Object)
173     Вызывает AddedObjects.Add(Object)
177 Возвращает AddedObjects
```

<a id="sym-137825"></a>

## UE::MultiUserClient::Replication::FOnlineClient::ApplyDefaultFrequencySettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.cpp, строка 180 · function

```
void UE::MultiUserClient::Replication::FOnlineClient::ApplyDefaultFrequencySettings(const TArray<UObject * > & AddedObjects)
```

AST · строки 180–191

```
182 Объявляет — UMultiUserReplicationSettings* Settings = UMultiUserReplicationSettings::Get();
183 Перебор — for (UObject* AddedObject : AddedObjects)
185   Объявляет — const TOptional<FConcertObjectReplicationSettings> FrequencyOverride = Settings->DetermineObjectFrequencySettings(*AddedObject);
186   Если (FrequencyOverride)
188     Вызывает LocalFrequencyChangeTracker.AddOverride(AddedObject, *FrequencyOverride)
```

<a id="sym-137826"></a>

## UE::MultiUserClient::Replication::FOnlineClient::OnAuthoritySubmissionCompleted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.cpp, строка 193 · function

```
void UE::MultiUserClient::Replication::FOnlineClient::OnAuthoritySubmissionCompleted(const FSubmitAuthorityChangesRequest & Request,const FSubmitAuthorityChangesResponse & Response)
```

AST · строки 193–205

```
195 Если (!Response.Response)
197   Завершает вызов без значения
201 Перебор — for (const TPair<FSoftObjectPath, FConcertStreamArray>& RejectedObjectPair : Response.Response.GetValue().RejectedObjects)
203   Вызывает LocalAuthorityDiffer.ClearAuthorityChange({ RejectedObjectPair.Key })
```

<a id="sym-137827"></a>

## UE::MultiUserClient::Replication::FOnlineClient::FOnlineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 52 · prototype

```
UE::MultiUserClient::Replication::FOnlineClient::FOnlineClient(const FGuid & EndpointId,FReplicationDiscoveryContainer & InDiscoveryContainer UE_LIFETIMEBOUND,FGlobalAuthorityCache & InAuthorityCache UE_LIFETIMEBOUND,UMultiUserReplicationStream & InClientStreamContent UE_LIFETIMEBOUND,TUniquePtr<IClientStreamSynchronizer> InStreamSynchronizer,TUniquePtr<IClientAuthoritySynchronizer> InAuthoritySynchronizer,TUniquePtr<ISubmissionWorkflow> InSubmissionWorkflow)
```

Комментарий исходника

```
@param EndpointId The endpoint ID this instance corresponds to.
@param InDiscoveryContainer Used for auto-discovering properties added to this client's stream. The caller ensures it outlives the constructed instance.
@param InAuthorityCache Caches authority state of all clients. Passed to subsystems. The caller ensures it outlives the constructed instance.
@param InClientStreamContent Object that this client's stream changes are to be written into. The caller ensures it outlives the constructed instance.
@param InStreamSynchronizer Implementation for obtaining stream registered on server. The constructed instance takes ownership.
@param InAuthoritySynchronizer Implementation for obtaining the client's authority state on server. The constructed instance takes ownership.
@param InSubmissionWorkflow Implementation for for changing client streams and authority on the server. The constructed instance takes ownership.
```

<a id="sym-137828"></a>

## UE::MultiUserClient::Replication::FOnlineClient::~FOnlineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 61 · prototype

```
UE::MultiUserClient::Replication::FOnlineClient::~FOnlineClient()
```

[Разбор связанной реализации](symbols-0138.md#sym-137816)

<a id="sym-137829"></a>

## UE::MultiUserClient::Replication::FOnlineClient::GetClientStreamObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 63 · function

```
UMultiUserReplicationStream * UE::MultiUserClient::Replication::FOnlineClient::GetClientStreamObject() const
```

AST · строки 63–63

```
63 Возвращает ClientStreamContent
```

<a id="sym-137830"></a>

## UE::MultiUserClient::Replication::FOnlineClient::GetStreamExtender

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 64 · function

```
FMultiUserStreamExtender & UE::MultiUserClient::Replication::FOnlineClient::GetStreamExtender()
```

Границы Ctags · строки 64–64

```
64 Возвращает *StreamExtender
```

<a id="sym-137831"></a>

## UE::MultiUserClient::Replication::FOnlineClient::GetClientEditModel

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 73 · function

```
TSharedRef<ConcertSharedSlate::IEditableReplicationStreamModel> UE::MultiUserClient::Replication::FOnlineClient::GetClientEditModel() const
```

AST · строки 73–73

```
73 Возвращает LocalClientEditModel
```

<a id="sym-137832"></a>

## UE::MultiUserClient::Replication::FOnlineClient::GetStreamSynchronizer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 74 · function

```
IClientStreamSynchronizer & UE::MultiUserClient::Replication::FOnlineClient::GetStreamSynchronizer() const
```

Границы Ctags · строки 74–74

```
74 Возвращает *StreamSynchronizer.Get()
```

<a id="sym-137833"></a>

## UE::MultiUserClient::Replication::FOnlineClient::GetAuthoritySynchronizer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 75 · function

```
IClientAuthoritySynchronizer & UE::MultiUserClient::Replication::FOnlineClient::GetAuthoritySynchronizer() const
```

Границы Ctags · строки 75–75

```
75 Возвращает *AuthoritySynchronizer.Get()
```

<a id="sym-137834"></a>

## UE::MultiUserClient::Replication::FOnlineClient::GetStreamDiffer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 77 · function

```
const FStreamChangeTracker & UE::MultiUserClient::Replication::FOnlineClient::GetStreamDiffer() const
```

Границы Ctags · строки 77–77

```
77 Возвращает LocalClientStreamDiffer
```

<a id="sym-137835"></a>

## UE::MultiUserClient::Replication::FOnlineClient::GetStreamDiffer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 78 · function

```
FStreamChangeTracker & UE::MultiUserClient::Replication::FOnlineClient::GetStreamDiffer()
```

Границы Ctags · строки 78–78

```
78 Возвращает LocalClientStreamDiffer
```

<a id="sym-137836"></a>

## UE::MultiUserClient::Replication::FOnlineClient::GetAuthorityDiffer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 80 · function

```
const FAuthorityChangeTracker & UE::MultiUserClient::Replication::FOnlineClient::GetAuthorityDiffer() const
```

Границы Ctags · строки 80–80

```
80 Возвращает LocalAuthorityDiffer
```

<a id="sym-137837"></a>

## UE::MultiUserClient::Replication::FOnlineClient::GetAuthorityDiffer

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 81 · function

```
FAuthorityChangeTracker & UE::MultiUserClient::Replication::FOnlineClient::GetAuthorityDiffer()
```

Границы Ctags · строки 81–81

```
81 Возвращает LocalAuthorityDiffer
```

<a id="sym-137838"></a>

## UE::MultiUserClient::Replication::FOnlineClient::GetSubmissionWorkflow

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 84 · function

```
const ISubmissionWorkflow & UE::MultiUserClient::Replication::FOnlineClient::GetSubmissionWorkflow() const
```

Границы Ctags · строки 84–84

```
84 Возвращает *SubmissionWorkflow
```

<a id="sym-137839"></a>

## UE::MultiUserClient::Replication::FOnlineClient::GetSubmissionWorkflow

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 85 · function

```
ISubmissionWorkflow & UE::MultiUserClient::Replication::FOnlineClient::GetSubmissionWorkflow()
```

Границы Ctags · строки 85–85

```
85 Возвращает *SubmissionWorkflow
```

<a id="sym-137840"></a>

## UE::MultiUserClient::Replication::FOnlineClient::GetSubmissionQueue

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 87 · function

```
FSubmissionQueue & UE::MultiUserClient::Replication::FOnlineClient::GetSubmissionQueue()
```

Границы Ctags · строки 87–87

```
87 Возвращает SubmissionQueue
```

<a id="sym-137841"></a>

## UE::MultiUserClient::Replication::FOnlineClient::GetExternalRequestHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 89 · function

```
FExternalClientChangeRequestHandler & UE::MultiUserClient::Replication::FOnlineClient::GetExternalRequestHandler()
```

Границы Ctags · строки 89–89

```
89 Возвращает ExternalRequestHandler
```

<a id="sym-137842"></a>

## UE::MultiUserClient::Replication::FOnlineClient::GetEndpointId

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 92 · function

```
const FGuid & UE::MultiUserClient::Replication::FOnlineClient::GetEndpointId() const
```

Границы Ctags · строки 92–92

```
92 Возвращает EndpointId
```

<a id="sym-137843"></a>

## UE::MultiUserClient::Replication::FOnlineClient::AllowsEditing

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 94 · prototype

```
bool UE::MultiUserClient::Replication::FOnlineClient::AllowsEditing() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137817)

Комментарий исходника

```
@return Whether it is allowed to edit the stream and authority for this client.
```

<a id="sym-137844"></a>

## UE::MultiUserClient::Replication::FOnlineClient::operator ==

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 96 · function

```
bool UE::MultiUserClient::Replication::FOnlineClient::operator ==(const FOnlineClient & Client) const
```

AST · строки 96–96

```
96 Возвращает GetEndpointId() == Client.GetEndpointId()
```

<a id="sym-137845"></a>

## UE::MultiUserClient::Replication::FOnlineClient::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 98 · prototype

```
UE::MultiUserClient::Replication::FOnlineClient::DECLARE_MULTICAST_DELEGATE(FOnModelExternallyChanged)
```

Явное объявление · строки 98–98

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnModelExternallyChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-137846"></a>

## UE::MultiUserClient::Replication::FOnlineClient::OnModelChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 105 · function

```
FOnModelExternallyChanged & UE::MultiUserClient::Replication::FOnlineClient::OnModelChanged()
```

Границы Ctags · строки 105–105

```
105 Возвращает OnModelChangedDelegate
```

<a id="sym-137847"></a>

## UE::MultiUserClient::Replication::FOnlineClient::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 107 · prototype

```
UE::MultiUserClient::Replication::FOnlineClient::DECLARE_MULTICAST_DELEGATE(FOnHiearchyNeedsRefresh)
```

Явное объявление · строки 107–107

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHiearchyNeedsRefresh). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-137848"></a>

## UE::MultiUserClient::Replication::FOnlineClient::OnHierarchyNeedsRefresh

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 109 · function

```
FOnHiearchyNeedsRefresh & UE::MultiUserClient::Replication::FOnlineClient::OnHierarchyNeedsRefresh()
```

Границы Ctags · строки 109–109

```
109 Возвращает OnHierarchyNeedsRefreshDelegate
```

<a id="sym-137849"></a>

## UE::MultiUserClient::Replication::FOnlineClient::OnObjectsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 175 · prototype

```
void UE::MultiUserClient::Replication::FOnlineClient::OnObjectsChanged(TConstArrayView<UObject * > AddedObjects,TConstArrayView<FSoftObjectPath> RemovedObjects,ConcertSharedSlate::EReplicatedObjectChangeReason ReplicatedObjectChangeReason)
```

[Разбор связанной реализации](symbols-0138.md#sym-137818)

Комментарий исходника

```
Respond to model changing
```

<a id="sym-137850"></a>

## UE::MultiUserClient::Replication::FOnlineClient::OnPropertiesChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 176 · prototype

```
void UE::MultiUserClient::Replication::FOnlineClient::OnPropertiesChanged()
```

[Разбор связанной реализации](symbols-0138.md#sym-137819)

<a id="sym-137851"></a>

## UE::MultiUserClient::Replication::FOnlineClient::OnServerStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 178 · prototype

```
void UE::MultiUserClient::Replication::FOnlineClient::OnServerStateChanged()
```

[Разбор связанной реализации](symbols-0138.md#sym-137820)

<a id="sym-137852"></a>

## UE::MultiUserClient::Replication::FOnlineClient::DeferOnModelChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 181 · prototype

```
void UE::MultiUserClient::Replication::FOnlineClient::DeferOnModelChanged()
```

[Разбор связанной реализации](symbols-0138.md#sym-137821)

Комментарий исходника

```
Defers rebuilding operations, such as refreshing state and calling OnModelChanged, in case there are multiple changes in the same frame.
```

<a id="sym-137853"></a>

## UE::MultiUserClient::Replication::FOnlineClient::ProcessOnModelChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 183 · prototype

```
void UE::MultiUserClient::Replication::FOnlineClient::ProcessOnModelChanged()
```

[Разбор связанной реализации](symbols-0138.md#sym-137822)

Комментарий исходника

```
Processes all changes that have happened to the stream this frame.
```

<a id="sym-137854"></a>

## UE::MultiUserClient::Replication::FOnlineClient::DetermineAddedObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 186 · prototype

```
TArray<UObject * > UE::MultiUserClient::Replication::FOnlineClient::DetermineAddedObjects() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137824)

Комментарий исходника

```
Determines the objects that were newly added.
```

<a id="sym-137855"></a>

## UE::MultiUserClient::Replication::FOnlineClient::ApplyDefaultFrequencySettings

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 189 · prototype

```
void UE::MultiUserClient::Replication::FOnlineClient::ApplyDefaultFrequencySettings(const TArray<UObject * > & ChangeData)
```

[Разбор связанной реализации](symbols-0138.md#sym-137825)

Комментарий исходника

```
Applies default replication frequency settings specified in the Multi User settings
```

<a id="sym-137856"></a>

## UE::MultiUserClient::Replication::FOnlineClient::OnAuthoritySubmissionCompleted

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClient.h, строка 192 · prototype

```
void UE::MultiUserClient::Replication::FOnlineClient::OnAuthoritySubmissionCompleted(const FSubmitAuthorityChangesRequest & Request,const FSubmitAuthorityChangesResponse & Response)
```

[Разбор связанной реализации](symbols-0138.md#sym-137826)

Комментарий исходника

```
Removes authority if request fails
```

<a id="sym-137857"></a>

## UE::MultiUserClient::Replication::Private::MakeClientContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 19 · function

```
UMultiUserReplicationStream * UE::MultiUserClient::Replication::Private::MakeClientContent()
```

AST · строки 19–24

```
21 Объявляет — UMultiUserReplicationStream* Stream = NewObject<UMultiUserReplicationStream>(GetTransientPackage(), NAME_None, RF_Transient | RF_Transactional);
22 Записывает в Stream->StreamId значение MultiUserStreamID
23 Возвращает Stream
```

<a id="sym-137858"></a>

## UE::MultiUserClient::Replication::__anon1129f15b0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 39 · function

```
UE::MultiUserClient::Replication::__anon1129f15b0102()
```

Лямбда AST · строки 39–42

```
38 Захват лямбды — [this, InClient]
40 Объявляет — UMultiUserReplicationStream* ClientPreset = Private::MakeClientContent();
41 Возвращает FLocalClient(RegisteredExtenders, AuthorityCache, *ClientPreset, MakeUnique<FStreamSynchronizer_LocalClient>(InClient, ClientPreset->StreamId), InClient)
```

<a id="sym-137859"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::FOnlineClientManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 27 · function

```
UE::MultiUserClient::Replication::FOnlineClientManager::FOnlineClientManager(const TSharedRef<IConcertSyncClient> & InClient,const TSharedRef<IConcertClientSession> & InSession,FReplicationDiscoveryContainer & InRegisteredExtenders,FStreamAndAuthorityQueryService & InQueryService)
```

AST · строки 27–52

```
33 Инициализирует — : ConcertClient(InClient) , Session(InSession) , RegisteredExtenders(InRegisteredExtenders) , QueryService(InQueryService) , AuthorityCache(*this) , LocalClient([this, InClient]() { UMultiUserReplicationStream* ClientPreset = Private::MakeClientContent(); return FLocalClient(RegisteredExtenders, AuthorityCache, *ClientPreset, MakeUnique<FStreamSynchronizer_LocalClient>(InClient, ClientPreset->StreamId), InClient); }()) , ReassignmentLogic(*this)
45 Вызывает AuthorityCache.RegisterEvents()
46 Вызывает InSession->OnSessionClientChanged().AddRaw(this, &FOnlineClientManager::OnSessionClientChanged)
48 Перебор — for (const FGuid& ClientEndpointId : InSession->GetSessionClientEndpointIds())
50   Вызывает CreateRemoteClient(ClientEndpointId)
```

<a id="sym-137860"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::~FOnlineClientManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 54 · function

```
UE::MultiUserClient::Replication::FOnlineClientManager::~FOnlineClientManager()
```

AST · строки 54–60

```
56 Если (const TSharedPtr<IConcertClientSession> SessionPin = Session.Pin())
58   Вызывает SessionPin->OnSessionClientChanged().RemoveAll(this)
```

<a id="sym-137861"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::GetRemoteClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 62 · function

```
TArray<TNonNullPtr<const FRemoteClient>> UE::MultiUserClient::Replication::FOnlineClientManager::GetRemoteClients() const
```

AST · строки 62–70

```
64 Объявляет — TArray<TNonNullPtr<const FRemoteClient>> Result;
65 Вызывает Algo::Transform(RemoteClients, Result, [](const TUniquePtr<FRemoteClient>& Client) -> TNonNullPtr<const FRemoteClient> { return Client.Get(); })
69 Возвращает Result
```

<a id="sym-137862"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::GetRemoteClients::__anon1129f15b0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 66 · function

```
TNonNullPtr<const FRemoteClient> UE::MultiUserClient::Replication::FOnlineClientManager::GetRemoteClients::__anon1129f15b0202(const TUniquePtr<FRemoteClient>& Client)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — []
67 Возвращает Client.Get()
```

<a id="sym-137863"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::GetRemoteClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 72 · function

```
TArray<TNonNullPtr<FRemoteClient>> UE::MultiUserClient::Replication::FOnlineClientManager::GetRemoteClients()
```

AST · строки 72–80

```
74 Объявляет — TArray<TNonNullPtr<FRemoteClient>> Result;
75 Вызывает Algo::Transform(RemoteClients, Result, [](const TUniquePtr<FRemoteClient>& Client) -> TNonNullPtr<FRemoteClient> { return Client.Get(); })
79 Возвращает Result
```

<a id="sym-137864"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::GetRemoteClients::__anon1129f15b0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 76 · function

```
TNonNullPtr<FRemoteClient> UE::MultiUserClient::Replication::FOnlineClientManager::GetRemoteClients::__anon1129f15b0302(const TUniquePtr<FRemoteClient>& Client)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — []
77 Возвращает Client.Get()
```

<a id="sym-137865"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::GetClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 82 · function

```
TArray<TNonNullPtr<const FOnlineClient>> UE::MultiUserClient::Replication::FOnlineClientManager::GetClients(TFunctionRef<bool (const FOnlineClient & Client)> Predicate) const
```

AST · строки 82–94

```
84 Объявляет — TArray<TNonNullPtr<const FOnlineClient>> Result;
85 Вызывает ForEachClient([&Predicate, &Result](const FOnlineClient& Client) { if (Predicate(Client)) { Result.Add(&Client); } return EBreakBehavior::Continue; })
93 Возвращает Result
```

<a id="sym-137866"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::GetClients::__anon1129f15b0402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 86 · function

```
UE::MultiUserClient::Replication::FOnlineClientManager::GetClients::__anon1129f15b0402(const FOnlineClient& Client)
```

Лямбда AST · строки 86–92

```
85 Захват лямбды — [&Predicate, &Result]
87 Если (Predicate(Client))
89   Вызывает Result.Add(&Client)
91 Возвращает EBreakBehavior::Continue
```

<a id="sym-137867"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::FindRemoteClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 96 · function

```
const FRemoteClient * UE::MultiUserClient::Replication::FOnlineClientManager::FindRemoteClient(const FGuid & EndpointId) const
```

AST · строки 96–103

```
98 Объявляет — const TUniquePtr<FRemoteClient>* Client = RemoteClients.FindByPredicate([&EndpointId](const TUniquePtr<FRemoteClient>& Client) { return Client->GetEndpointId() == EndpointId; });
102 Возвращает Client ? Client->Get() : nullptr
```

<a id="sym-137868"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::FindRemoteClient::__anon1129f15b0502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 99 · function

```
UE::MultiUserClient::Replication::FOnlineClientManager::FindRemoteClient::__anon1129f15b0502(const TUniquePtr<FRemoteClient>& Client)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [&EndpointId]
100 Возвращает Client->GetEndpointId() == EndpointId
```

<a id="sym-137869"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::ForEachClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 105 · function

```
void UE::MultiUserClient::Replication::FOnlineClientManager::ForEachClient(TFunctionRef<EBreakBehavior (const FOnlineClient &)> ProcessClient) const
```

AST · строки 105–118

```
107 Если (ProcessClient(GetLocalClient()) == EBreakBehavior::Break)
109   Завершает вызов без значения
111 Перебор — for (const TNonNullPtr<const FRemoteClient>& RemoteClient : GetRemoteClients())
113   Если (ProcessClient(*RemoteClient) == EBreakBehavior::Break)
115     Завершает вызов без значения
```

<a id="sym-137870"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::ForEachClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 120 · function

```
void UE::MultiUserClient::Replication::FOnlineClientManager::ForEachClient(TFunctionRef<EBreakBehavior (FOnlineClient &)> ProcessClient)
```

AST · строки 120–128

```
122 Объявляет — const FOnlineClientManager* ConstThis = this;
123 Вызывает ConstThis->ForEachClient([&ProcessClient](const FOnlineClient& Client) { // const_cast safe here because remote clients are never const and GetLocalClient() is not const here since this overload is non-const return ProcessClient(const_cast<FOnlineClient&>(Client)); })
```

<a id="sym-137871"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::ForEachClient::__anon1129f15b0602

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 124 · function

```
UE::MultiUserClient::Replication::FOnlineClientManager::ForEachClient::__anon1129f15b0602(const FOnlineClient& Client)
```

Лямбда AST · строки 124–127

```
123 Захват лямбды — [&ProcessClient]
126 Возвращает ProcessClient(const_cast<FOnlineClient&>(Client))
```

<a id="sym-137872"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::AddReferencedObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 130 · function

```
void UE::MultiUserClient::Replication::FOnlineClientManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 130–139

```
132 Вызывает ForEachClient([&Collector](const FOnlineClient& Client) { TObjectPtr<UMultiUserReplicationStream> Content = Client.GetClientStreamObject(); Collector.AddReferencedObject(Content); ensureMsgf(Content == Client.GetClientStreamObject(), TEXT("Did not expect reference to be obliterated")); return EBreakBehavior::Continue; })
```

<a id="sym-137873"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::AddReferencedObjects::__anon1129f15b0702

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 133 · function

```
UE::MultiUserClient::Replication::FOnlineClientManager::AddReferencedObjects::__anon1129f15b0702(const FOnlineClient& Client)
```

Лямбда AST · строки 133–138

```
132 Захват лямбды — [&Collector]
134 Объявляет — TObjectPtr<UMultiUserReplicationStream> Content = Client.GetClientStreamObject();
135 Вызывает Collector.AddReferencedObject(Content)
136 Вызывает ensureMsgf(Content == Client.GetClientStreamObject(), TEXT("Did not expect reference to be obliterated"))
137 Возвращает EBreakBehavior::Continue
```

<a id="sym-137874"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::OnSessionClientChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 141 · function

```
void UE::MultiUserClient::Replication::FOnlineClientManager::OnSessionClientChanged(IConcertClientSession &,EConcertClientStatus NewStatus,const FConcertSessionClientInfo & ClientInfo)
```

AST · строки 141–177

```
143 Объявляет — const FGuid& ClientEndpointId = ClientInfo.ClientEndpointId;
144 Выбор ветви — switch (NewStatus)
147   Ветка EConcertClientStatus::Connected
148     Вызывает CreateRemoteClient(ClientEndpointId)
149     Выходит из ближайшего цикла или switch — break;
151   Ветка EConcertClientStatus::Disconnected
153     Объявляет — const int32 Index = RemoteClients.IndexOfByPredicate( [&ClientEndpointId](const TUniquePtr<FRemoteClient>& Client) { return Client->GetEndpointId() == ClientEndpointId; });
158     Если (!ensure(RemoteClients.IsValidIndex(Index)))
160       Завершает вызов без значения
164     Объявляет — const TUniquePtr<FRemoteClient> Client = MoveTemp(RemoteClients[Index]);
165     Вызывает OnPreRemoteClientRemovedDelegate.Broadcast(*Client.Get())
166     Вызывает RemoteClients.RemoveAtSwap(Index)
169     Вызывает OnRemoteClientsChangedDelegate.Broadcast()
171     Выходит из ближайшего цикла или switch — break;
173   Ветка EConcertClientStatus::Updated
174     Выходит из ближайшего цикла или switch — break;
175   Ветка default
175     Вызывает checkNoEntry()
```

<a id="sym-137875"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::OnSessionClientChanged::__anon1129f15b0802

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 155 · function

```
UE::MultiUserClient::Replication::FOnlineClientManager::OnSessionClientChanged::__anon1129f15b0802(const TUniquePtr<FRemoteClient>& Client)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — [&ClientEndpointId]
156 Возвращает Client->GetEndpointId() == ClientEndpointId
```

<a id="sym-137876"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::CreateRemoteClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.cpp, строка 179 · function

```
void UE::MultiUserClient::Replication::FOnlineClientManager::CreateRemoteClient(const FGuid & ClientEndpointId,bool bBroadcastDelegate)
```

AST · строки 179–199

```
181 Объявляет — TUniquePtr<FRemoteClient> RemoteClientPtr = MakeUnique<FRemoteClient>( ClientEndpointId, RegisteredExtenders, ConcertClient->GetConcertClient(), AuthorityCache, *Private::MakeClientContent(), QueryService );
189 Объявляет — FRemoteClient& RemoteClient = *RemoteClientPtr;
190 Вызывает RemoteClients.Emplace( MoveTemp(RemoteClientPtr) )
194 Если (bBroadcastDelegate)
196   Вызывает OnPostRemoteClientAddedDelegate.Broadcast(RemoteClient)
197   Вызывает OnRemoteClientsChangedDelegate.Broadcast()
```

<a id="sym-137877"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::FOnlineClientManager

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 48 · prototype

```
UE::MultiUserClient::Replication::FOnlineClientManager::FOnlineClientManager(const TSharedRef<IConcertSyncClient> & InClient,const TSharedRef<IConcertClientSession> & InSession,FReplicationDiscoveryContainer & InRegisteredExtenders UE_LIFETIMEBOUND,FStreamAndAuthorityQueryService & InQueryService UE_LIFETIMEBOUND)
```

Комментарий исходника

```
@param InClient The local client. The owning FMultiUserReplicationManager ensures it outlives the constructed instance.
@param InSession The session to observe. The owning FMultiUserReplicationManager ensures it outlives the constructed instance.
@param InRegisteredExtenders Used for auto-discovering properties added to this client's stream. Passed to the clients. The owning FMultiUserReplicationManager ensures it outlives the constructed instance.
@param InQueryService Used for querying info about clients' streams. Passed to the clients. The owning FMultiUserReplicationManager ensures it outlives the constructed instance.
```

<a id="sym-137878"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::GetLocalClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 56 · function

```
const FLocalClient & UE::MultiUserClient::Replication::FOnlineClientManager::GetLocalClient() const
```

Границы Ctags · строки 56–56

```
56 Возвращает LocalClient
```

<a id="sym-137879"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::GetLocalClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 57 · function

```
FLocalClient & UE::MultiUserClient::Replication::FOnlineClientManager::GetLocalClient()
```

Границы Ctags · строки 57–57

```
57 Возвращает LocalClient
```

<a id="sym-137880"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::GetRemoteClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 58 · prototype

```
TArray<TNonNullPtr<const FRemoteClient>> UE::MultiUserClient::Replication::FOnlineClientManager::GetRemoteClients() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137861)

<a id="sym-137881"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::GetRemoteClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 59 · prototype

```
TArray<TNonNullPtr<FRemoteClient>> UE::MultiUserClient::Replication::FOnlineClientManager::GetRemoteClients()
```

[Разбор связанной реализации](symbols-0138.md#sym-137863)

<a id="sym-137882"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::__anon3ac907c00102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 62 · function

```
UE::MultiUserClient::Replication::FOnlineClientManager::__anon3ac907c00102(const auto&)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — []
62 Возвращает true
```

<a id="sym-137883"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::GetClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 62 · prototype

```
TArray<TNonNullPtr<const FOnlineClient>> UE::MultiUserClient::Replication::FOnlineClientManager::GetClients(TFunctionRef<bool (const FOnlineClient & Client)> Predicate=[](const auto &){}) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137865)

Комментарий исходника

```
@return Gets all clients given a predicate
```

<a id="sym-137884"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::GetAuthorityCache

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 64 · function

```
const FGlobalAuthorityCache & UE::MultiUserClient::Replication::FOnlineClientManager::GetAuthorityCache() const
```

Границы Ctags · строки 64–64

```
64 Возвращает AuthorityCache
```

<a id="sym-137885"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::GetAuthorityCache

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 65 · function

```
FGlobalAuthorityCache & UE::MultiUserClient::Replication::FOnlineClientManager::GetAuthorityCache()
```

Границы Ctags · строки 65–65

```
65 Возвращает AuthorityCache
```

<a id="sym-137886"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::GetReassignmentLogic

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 67 · function

```
const FReassignObjectPropertiesLogic & UE::MultiUserClient::Replication::FOnlineClientManager::GetReassignmentLogic() const
```

Границы Ctags · строки 67–67

```
67 Возвращает ReassignmentLogic
```

<a id="sym-137887"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::GetReassignmentLogic

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 68 · function

```
FReassignObjectPropertiesLogic & UE::MultiUserClient::Replication::FOnlineClientManager::GetReassignmentLogic()
```

Границы Ctags · строки 68–68

```
68 Возвращает ReassignmentLogic
```

<a id="sym-137888"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::FindRemoteClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 71 · prototype

```
const FRemoteClient * UE::MultiUserClient::Replication::FOnlineClientManager::FindRemoteClient(const FGuid & EndpointId) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137867)

Комментарий исходника

```
Util for finding a remote client by its EndpointId.
```

<a id="sym-137889"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::FindRemoteClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 72 · function

```
FRemoteClient * UE::MultiUserClient::Replication::FOnlineClientManager::FindRemoteClient(const FGuid & EndpointId)
```

AST · строки 72–76

```
74 Объявляет — const FOnlineClientManager* ConstThis = this;
75 Возвращает const_cast<FRemoteClient*>(ConstThis->FindRemoteClient(EndpointId))
```

<a id="sym-137890"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::FindClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 79 · function

```
const FOnlineClient * UE::MultiUserClient::Replication::FOnlineClientManager::FindClient(const FGuid & EndpointId) const
```

AST · строки 79–84

```
81 Возвращает GetLocalClient().GetEndpointId() == EndpointId ? &GetLocalClient() : static_cast<const FOnlineClient*>(FindRemoteClient(EndpointId))
```

<a id="sym-137891"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::FindClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 85 · function

```
FOnlineClient * UE::MultiUserClient::Replication::FOnlineClientManager::FindClient(const FGuid & EndpointId)
```

AST · строки 85–89

```
87 Объявляет — const FOnlineClientManager* ConstThis = this;
88 Возвращает const_cast<FOnlineClient*>(ConstThis->FindClient(EndpointId))
```

<a id="sym-137892"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::ForEachClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 92 · prototype

```
void UE::MultiUserClient::Replication::FOnlineClientManager::ForEachClient(TFunctionRef<EBreakBehavior (const FOnlineClient &)> ProcessClient) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137869)

Комментарий исходника

```
Iterates through every client
```

<a id="sym-137893"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::ForEachClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 94 · prototype

```
void UE::MultiUserClient::Replication::FOnlineClientManager::ForEachClient(TFunctionRef<EBreakBehavior (FOnlineClient &)> ProcessClient)
```

[Разбор связанной реализации](symbols-0138.md#sym-137870)

Комментарий исходника

```
Iterates through every client
```

<a id="sym-137894"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 96 · prototype

```
UE::MultiUserClient::Replication::FOnlineClientManager::DECLARE_MULTICAST_DELEGATE(FRemoteClientsChanged)
```

Явное объявление · строки 96–96

```
Объявляет многоадресный делегат. Аргументы объявления — (FRemoteClientsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-137895"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::OnRemoteClientsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 98 · function

```
FRemoteClientsChanged & UE::MultiUserClient::Replication::FOnlineClientManager::OnRemoteClientsChanged()
```

Границы Ctags · строки 98–98

```
98 Возвращает OnRemoteClientsChangedDelegate
```

<a id="sym-137896"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 100 · prototype

```
UE::MultiUserClient::Replication::FOnlineClientManager::DECLARE_MULTICAST_DELEGATE_OneParam(FRemoteClientDelegate,FRemoteClient &)
```

Явное объявление · строки 100–100

```
Объявляет многоадресный делегат. Аргументы объявления — (FRemoteClientDelegate,FRemoteClient &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-137897"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::OnPostRemoteClientAdded

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 102 · function

```
FRemoteClientDelegate & UE::MultiUserClient::Replication::FOnlineClientManager::OnPostRemoteClientAdded()
```

Границы Ctags · строки 102–102

```
102 Возвращает OnPostRemoteClientAddedDelegate
```

<a id="sym-137898"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::OnPreRemoteClientRemoved

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 104 · function

```
FRemoteClientDelegate & UE::MultiUserClient::Replication::FOnlineClientManager::OnPreRemoteClientRemoved()
```

Границы Ctags · строки 104–104

```
104 Возвращает OnPreRemoteClientRemovedDelegate
```

<a id="sym-137899"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::AddReferencedObjects

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 107 · prototype

```
void UE::MultiUserClient::Replication::FOnlineClientManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0138.md#sym-137872)

Комментарий исходника

```
~ Begin FGCObject Interface
```

<a id="sym-137900"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::GetReferencerName

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 108 · function

```
FString UE::MultiUserClient::Replication::FOnlineClientManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FReplicationStreamSynchronizer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает TEXT("FReplicationStreamSynchronizer")
```

<a id="sym-137901"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::OnSessionClientChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 156 · prototype

```
void UE::MultiUserClient::Replication::FOnlineClientManager::OnSessionClientChanged(IConcertClientSession &,EConcertClientStatus NewStatus,const FConcertSessionClientInfo & ClientInfo)
```

[Разбор связанной реализации](symbols-0138.md#sym-137874)

Комментарий исходника

```
Updates RemoteClients depending on the change.
```

<a id="sym-137902"></a>

## UE::MultiUserClient::Replication::FOnlineClientManager::CreateRemoteClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/OnlineClientManager.h, строка 159 · prototype

```
void UE::MultiUserClient::Replication::FOnlineClientManager::CreateRemoteClient(const FGuid & ClientEndpointId,bool bBroadcastDelegate=true)
```

[Разбор связанной реализации](symbols-0138.md#sym-137876)

Комментарий исходника

```
Shared logic for creating a remote client.
```

<a id="sym-137903"></a>

## UE::MultiUserClient::Replication::FRemoteClient::FRemoteClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/RemoteClient.cpp, строка 13 · function

```
UE::MultiUserClient::Replication::FRemoteClient::FRemoteClient(const FGuid & InConcertClientId,FReplicationDiscoveryContainer & InDiscoveryContainer,TSharedRef<IConcertClient> InClient,FGlobalAuthorityCache & InAuthorityCache,UMultiUserReplicationStream & InClientStreamContent,FStreamAndAuthorityQueryService & QueryService)
```

AST · строки 13–29

```
21 Инициализирует — : FOnlineClient( InConcertClientId, InDiscoveryContainer, InAuthorityCache, InClientStreamContent, MakeUnique<FStreamSynchronizer_RemoteClient>(InConcertClientId, QueryService), MakeUnique<FAuthoritySynchronizer_RemoteClient>(InConcertClientId,QueryService), MakeUnique<FSubmissionWorkflow_RemoteClient>(InClient->GetCurrentSession().ToSharedRef(), InConcertClientId))
29 Пустое тело функции.
```

<a id="sym-137904"></a>

## UE::MultiUserClient::Replication::FRemoteClient::FRemoteClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/Online/RemoteClient.h, строка 28 · prototype

```
UE::MultiUserClient::Replication::FRemoteClient::FRemoteClient(const FGuid & InConcertClientId,FReplicationDiscoveryContainer & InDiscoveryContainer UE_LIFETIMEBOUND,TSharedRef<IConcertClient> InClient,FGlobalAuthorityCache & InAuthorityCache UE_LIFETIMEBOUND,UMultiUserReplicationStream & InClientStreamContent UE_LIFETIMEBOUND,FStreamAndAuthorityQueryService & QueryService UE_LIFETIMEBOUND)
```

Комментарий исходника

```
@param InConcertClientId The endpoint ID this instance corresponds to.
@param InDiscoveryContainer Used for auto-discovering properties added to this client's stream. The caller ensures it outlives the constructed instance.
@param InClient The local editor's running client. Passed to subsystems so they can send messages to the current session. Keeps strong reference.
@param InAuthorityCache Caches authority state of all clients. Passed to subsystems. The caller ensures it outlives the constructed instance.
@param InClientStreamContent Object that this client's stream changes are to be written into. The caller ensures it outlives the constructed instance.
@param QueryService Service shared across remote clients which periodically asks the server about this client's state. The caller ensures it outlives the constructed instance.
```

<a id="sym-137905"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::FUnifiedClientView

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.cpp, строка 15 · function

```
UE::MultiUserClient::Replication::FUnifiedClientView::FUnifiedClientView(IConcertSyncClient & SyncClient,FOnlineClientManager & OnlineClientManager,FOfflineClientManager & OfflineClientManager)
```

AST · строки 15–29

```
20 Инициализирует — : SyncClient(SyncClient) , OnlineClientManager(OnlineClientManager) , OfflineClientManager(OfflineClientManager) , StreamCache(*this, OnlineClientManager, OfflineClientManager)
27 Вызывает OnlineClientManager.OnRemoteClientsChanged().AddRaw(this, &FUnifiedClientView::BroadcastOnClientsChanged)
28 Вызывает OfflineClientManager.OnClientsChanged().AddRaw(this, &FUnifiedClientView::BroadcastOnClientsChanged)
```

<a id="sym-137906"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::~FUnifiedClientView

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.cpp, строка 31 · function

```
UE::MultiUserClient::Replication::FUnifiedClientView::~FUnifiedClientView()
```

AST · строки 31–35

```
33 Вызывает OnlineClientManager.OnRemoteClientsChanged().RemoveAll(this)
34 Вызывает OfflineClientManager.OnClientsChanged().RemoveAll(this)
```

<a id="sym-137907"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.cpp, строка 37 · function

```
TArray<FGuid> UE::MultiUserClient::Replication::FUnifiedClientView::GetClients() const
```

AST · строки 37–46

```
39 Объявляет — TArray<FGuid> Result;
40 Вызывает ForEachClient([&Result](const FGuid& ClientId) { Result.Add(ClientId); return EBreakBehavior::Continue; })
45 Возвращает Result
```

<a id="sym-137908"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetClients::__anonfe74ce260102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.cpp, строка 41 · function

```
UE::MultiUserClient::Replication::FUnifiedClientView::GetClients::__anonfe74ce260102(const FGuid& ClientId)
```

Лямбда AST · строки 41–44

```
40 Захват лямбды — [&Result]
42 Вызывает Result.Add(ClientId)
43 Возвращает EBreakBehavior::Continue
```

<a id="sym-137909"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetOnlineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.cpp, строка 48 · function

```
TArray<FGuid> UE::MultiUserClient::Replication::FUnifiedClientView::GetOnlineClients() const
```

AST · строки 48–57

```
50 Объявляет — TArray<FGuid> Result;
51 Вызывает ForEachOnlineClient([&Result](const FGuid& ClientId) { Result.Add(ClientId); return EBreakBehavior::Continue; })
56 Возвращает Result
```

<a id="sym-137910"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetOnlineClients::__anonfe74ce260202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.cpp, строка 52 · function

```
UE::MultiUserClient::Replication::FUnifiedClientView::GetOnlineClients::__anonfe74ce260202(const FGuid& ClientId)
```

Лямбда AST · строки 52–55

```
51 Захват лямбды — [&Result]
53 Вызывает Result.Add(ClientId)
54 Возвращает EBreakBehavior::Continue
```

<a id="sym-137911"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetLocalClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.cpp, строка 59 · function

```
FGuid UE::MultiUserClient::Replication::FUnifiedClientView::GetLocalClient() const
```

AST · строки 59–62

```
61 Возвращает OnlineClientManager.GetLocalClient().GetEndpointId()
```

<a id="sym-137912"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetClientInfoByEndpoint

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.cpp, строка 64 · function

```
TOptional<FConcertClientInfo> UE::MultiUserClient::Replication::FUnifiedClientView::GetClientInfoByEndpoint(const FGuid & EndpointId) const
```

AST · строки 64–78

```
66 Объявляет — FConcertClientInfo ClientInfo;
67 Объявляет — const bool bIsOnline = ClientUtils::GetClientDisplayInfo(*SyncClient.GetConcertClient(), EndpointId, ClientInfo);
68 Если (bIsOnline)
70   Возвращает ClientInfo
73 Если (const FOfflineClient* OfflineClient = OfflineClientManager.FindClient(EndpointId))
75   Возвращает OfflineClient->GetClientInfo()
77 Возвращает {}
```

<a id="sym-137913"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetClientType

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.cpp, строка 80 · function

```
TOptional<EClientType> UE::MultiUserClient::Replication::FUnifiedClientView::GetClientType(const FGuid & EndpointId) const
```

AST · строки 80–95

```
82 Если (OnlineClientManager.GetLocalClient().GetEndpointId() == EndpointId)
84   Возвращает EClientType::Local
86 Если (OnlineClientManager.FindClient(EndpointId))
88   Возвращает EClientType::Remote
90 Если (OfflineClientManager.FindClient(EndpointId))
92   Возвращает EClientType::Offline
94 Возвращает {}
```

<a id="sym-137914"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetClientStreamById

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.cpp, строка 97 · function

```
TSharedPtr<const ConcertSharedSlate::IReplicationStreamModel> UE::MultiUserClient::Replication::FUnifiedClientView::GetClientStreamById(const FGuid & EndpointId) const
```

AST · строки 97–108

```
99 Если (const FOnlineClient* Client = OnlineClientManager.FindClient(EndpointId))
101   Возвращает Client->GetClientEditModel()
103 Если (const FOfflineClient* Client = OfflineClientManager.FindClient(EndpointId))
105   Возвращает Client->GetStreamModel()
107 Возвращает nullptr
```

<a id="sym-137915"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetEditableClientStreamById

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.cpp, строка 110 · function

```
TSharedPtr<ConcertSharedSlate::IEditableReplicationStreamModel> UE::MultiUserClient::Replication::FUnifiedClientView::GetEditableClientStreamById(const FGuid & EndpointId) const
```

AST · строки 110–114

```
112 Объявляет — const FOnlineClient* Client = OnlineClientManager.FindClient(EndpointId);
113 Возвращает Client ? Client->GetClientEditModel().ToSharedPtr() : nullptr
```

<a id="sym-137916"></a>

## UE::MultiUserClient::Replication::IsOnlineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 32 · function

```
bool UE::MultiUserClient::Replication::IsOnlineClient(EClientType Type)
```

AST · строки 32–32

```
32 Возвращает Type == EClientType::Local || Type == EClientType::Remote
```

<a id="sym-137917"></a>

## UE::MultiUserClient::Replication::IsOfflineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 33 · function

```
bool UE::MultiUserClient::Replication::IsOfflineClient(EClientType Type)
```

Результат определяет оператор == для левого операнда Type и правого операнда EClientType::Offline.

AST · строки 33–33

```
33 Возвращает Type == EClientType::Offline
```

<a id="sym-137918"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::FUnifiedClientView

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 46 · prototype

```
UE::MultiUserClient::Replication::FUnifiedClientView::FUnifiedClientView(IConcertSyncClient & SyncClient UE_LIFETIMEBOUND,FOnlineClientManager & OnlineClientManager UE_LIFETIMEBOUND,FOfflineClientManager & OfflineClientManager UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-137919"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::~FUnifiedClientView

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 51 · prototype

```
UE::MultiUserClient::Replication::FUnifiedClientView::~FUnifiedClientView()
```

[Разбор связанной реализации](symbols-0138.md#sym-137906)

<a id="sym-137920"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::ForEachClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 55 · prototype

```
requires std::is_invocable_r_v<EBreakBehavior,TLambda,const FGuid &> void UE::MultiUserClient::Replication::FUnifiedClientView::ForEachClient(TLambda && Callback) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137933)

Комментарий исходника

```
Enumerates the endpoint ID of every user; in the case of offline clients, only the latest associated ID is listed..
```

<a id="sym-137921"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::ForEachOnlineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 58 · prototype

```
requires std::is_invocable_r_v<EBreakBehavior,TLambda,const FGuid &> void UE::MultiUserClient::Replication::FUnifiedClientView::ForEachOnlineClient(TLambda && Callback) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137936)

Комментарий исходника

```
Enumerates the endpoint ID of every online client.
```

<a id="sym-137922"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 60 · prototype

```
TArray<FGuid> UE::MultiUserClient::Replication::FUnifiedClientView::GetClients() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137907)

<a id="sym-137923"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetOnlineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 61 · prototype

```
TArray<FGuid> UE::MultiUserClient::Replication::FUnifiedClientView::GetOnlineClients() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137909)

<a id="sym-137924"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetLocalClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 62 · prototype

```
FGuid UE::MultiUserClient::Replication::FUnifiedClientView::GetLocalClient() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137911)

<a id="sym-137925"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetClientInfoByEndpoint

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 65 · prototype

```
TOptional<FConcertClientInfo> UE::MultiUserClient::Replication::FUnifiedClientView::GetClientInfoByEndpoint(const FGuid & EndpointId) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137912)

Комментарий исходника

```
@return Client info associated with EndpointId.
```

<a id="sym-137926"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetClientType

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 67 · prototype

```
TOptional<EClientType> UE::MultiUserClient::Replication::FUnifiedClientView::GetClientType(const FGuid & EndpointId) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137913)

Комментарий исходника

```
@return Gets the type of client
```

<a id="sym-137927"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetClientStreamById

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 70 · prototype

```
TSharedPtr<const ConcertSharedSlate::IReplicationStreamModel> UE::MultiUserClient::Replication::FUnifiedClientView::GetClientStreamById(const FGuid & EndpointId) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137914)

Комментарий исходника

```
@return The stream model of the client associated with EndpointId.
```

<a id="sym-137928"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetEditableClientStreamById

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 72 · prototype

```
TSharedPtr<ConcertSharedSlate::IEditableReplicationStreamModel> UE::MultiUserClient::Replication::FUnifiedClientView::GetEditableClientStreamById(const FGuid & EndpointId) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137915)

Комментарий исходника

```
@return The editable stream model of the client associated with EndpointId, if EndpointId refers to an online client.
```

<a id="sym-137929"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetStreamCache

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 74 · function

```
const FUnifiedStreamCache & UE::MultiUserClient::Replication::FUnifiedClientView::GetStreamCache() const
```

Границы Ctags · строки 74–74

```
74 Возвращает StreamCache
```

<a id="sym-137930"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::GetStreamCache

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 75 · function

```
FUnifiedStreamCache & UE::MultiUserClient::Replication::FUnifiedClientView::GetStreamCache()
```

Границы Ctags · строки 75–75

```
75 Возвращает StreamCache
```

<a id="sym-137931"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::OnClientsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 78 · function

```
FSimpleMulticastDelegate UE::MultiUserClient::Replication::FUnifiedClientView::OnClientsChanged()
```

AST · строки 78–78

```
78 Возвращает OnClientsChangedDelegate
```

<a id="sym-137932"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::BroadcastOnClientsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 97 · function

```
void UE::MultiUserClient::Replication::FUnifiedClientView::BroadcastOnClientsChanged() const
```

Передаёт управление OnClientsChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–97

```
97 Вызывает OnClientsChangedDelegate.Broadcast()
```

<a id="sym-137933"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::ForEachClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 101 · function

```
requires std::is_invocable_r_v<EBreakBehavior,TLambda,const FGuid &> void UE::MultiUserClient::Replication::FUnifiedClientView::ForEachClient(TLambda && Callback) const
```

AST · строки 101–117

```
103 Объявляет — EBreakBehavior BreakBehavior = EBreakBehavior::Continue;
104 Вызывает OnlineClientManager.ForEachClient([&Callback, &BreakBehavior](const FOnlineClient& Client) { BreakBehavior = Callback(Client.GetEndpointId()); return BreakBehavior; })
109 Если (BreakBehavior == EBreakBehavior::Break)
111   Завершает вызов без значения
113 Вызывает OfflineClientManager.ForEachClient([&Callback](const FOfflineClient& Client) { return Callback(Client.GetLastAssociatedEndpoint()); })
```

<a id="sym-137934"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::ForEachClient::__anon599035cb0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 105 · function

```
UE::MultiUserClient::Replication::FUnifiedClientView::ForEachClient::__anon599035cb0102(const FOnlineClient& Client)
```

Лямбда AST · строки 105–108

```
104 Захват лямбды — [&Callback, &BreakBehavior]
106 Записывает в BreakBehavior значение Callback(Client.GetEndpointId())
107 Возвращает BreakBehavior
```

<a id="sym-137935"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::ForEachClient::__anon599035cb0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 114 · function

```
UE::MultiUserClient::Replication::FUnifiedClientView::ForEachClient::__anon599035cb0202(const FOfflineClient& Client)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [&Callback]
115 Возвращает Callback(Client.GetLastAssociatedEndpoint())
```

<a id="sym-137936"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::ForEachOnlineClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 120 · function

```
requires std::is_invocable_r_v<EBreakBehavior,TLambda,const FGuid &> void UE::MultiUserClient::Replication::FUnifiedClientView::ForEachOnlineClient(TLambda && Callback) const
```

AST · строки 120–126

```
122 Вызывает OnlineClientManager.ForEachClient([&Callback](const FOnlineClient& Client) { return Callback(Client.GetEndpointId()); })
```

<a id="sym-137937"></a>

## UE::MultiUserClient::Replication::FUnifiedClientView::ForEachOnlineClient::__anon599035cb0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientView.h, строка 123 · function

```
UE::MultiUserClient::Replication::FUnifiedClientView::ForEachOnlineClient::__anon599035cb0302(const FOnlineClient& Client)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [&Callback]
124 Возвращает Callback(Client.GetEndpointId())
```

<a id="sym-137938"></a>

## UE::MultiUserClient::Replication::GetClientDisplayString

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientViewExtensions.cpp, строка 13 · function

```
FString UE::MultiUserClient::Replication::GetClientDisplayString(const FUnifiedClientView & ClientView,const FGuid & ClientEndpointId,EDisplayStringOption Option)
```

AST · строки 13–16

```
15 Возвращает GetClientDisplayText(ClientView, ClientEndpointId, Option).ToString()
```

<a id="sym-137939"></a>

## UE::MultiUserClient::Replication::GetClientDisplayText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientViewExtensions.cpp, строка 18 · function

```
FText UE::MultiUserClient::Replication::GetClientDisplayText(const FUnifiedClientView & ClientView,const FGuid & ClientEndpointId,EDisplayStringOption Option)
```

AST · строки 18–31

```
20 Объявляет — const TOptional<FConcertClientInfo> ClientInfo = ClientView.GetClientInfoByEndpoint(ClientEndpointId);
21 Если (!ClientInfo)
23   Возвращает FText::GetEmpty()
27 Объявляет — const FText ParenthesesContent = Option == EDisplayStringOption::NameAndParentheses ? GetParenthesesContent(ClientView, ClientEndpointId) : FText::GetEmpty();
30 Возвращает ConcertSharedSlate::SClientName::GetDisplayText(*ClientInfo, ParenthesesContent)
```

<a id="sym-137940"></a>

## UE::MultiUserClient::Replication::GetParenthesesContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientViewExtensions.cpp, строка 33 · function

```
FText UE::MultiUserClient::Replication::GetParenthesesContent(const FUnifiedClientView & ClientView,const FGuid & ClientEndpointId)
```

AST · строки 33–49

```
35 Объявляет — const TOptional<EClientType> ClientType = ClientView.GetClientType(ClientEndpointId);
36 Если (!ClientType)
38   Возвращает FText::GetEmpty()
41 Если (ClientType == EClientType::Local)
43   Возвращает ConcertSharedSlate::ParenthesesClientNameContent::LocalClient
46 Возвращает IsOfflineClient(*ClientType) ? ConcertSharedSlate::ParenthesesClientNameContent::OfflineClient : FText::GetEmpty()
```

<a id="sym-137941"></a>

## UE::MultiUserClient::Replication::FindClientIdByStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientViewExtensions.cpp, строка 51 · function

```
TOptional<FGuid> UE::MultiUserClient::Replication::FindClientIdByStream(const FUnifiedClientView & ClientView,const ConcertSharedSlate::IReplicationStreamModel & SearchedStream)
```

AST · строки 51–65

```
53 Объявляет — TOptional<FGuid> Result;
54 Вызывает ClientView.ForEachClient([&ClientView, &SearchedStream, &Result](const FGuid& EndpointId) { const TSharedPtr<const ConcertSharedSlate::IReplicationStreamModel> ResolvedStream = ClientView.GetClientStreamById(EndpointId); if (ResolvedStream.Get() == &SearchedStream) { Result = EndpointId; return EBreakBehavior::Break; } return EBreakBehavior::Continue; })
64 Возвращает Result
```

<a id="sym-137942"></a>

## UE::MultiUserClient::Replication::FindClientIdByStream::__anon443902960102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientViewExtensions.cpp, строка 55 · function

```
UE::MultiUserClient::Replication::FindClientIdByStream::__anon443902960102(const FGuid& EndpointId)
```

Лямбда AST · строки 55–63

```
54 Захват лямбды — [&ClientView, &SearchedStream, &Result]
56 Объявляет — const TSharedPtr<const ConcertSharedSlate::IReplicationStreamModel> ResolvedStream = ClientView.GetClientStreamById(EndpointId);
57 Если (ResolvedStream.Get() == &SearchedStream)
59   Записывает в Result значение EndpointId
60   Возвращает EBreakBehavior::Break
62 Возвращает EBreakBehavior::Continue
```

<a id="sym-137943"></a>

## UE::MultiUserClient::Replication::GetSortedOnlineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientViewExtensions.cpp, строка 67 · function

```
TArray<FGuid> UE::MultiUserClient::Replication::GetSortedOnlineClients(const FUnifiedClientView & ClientView,EDisplayStringOption Option)
```

AST · строки 67–81

```
69 Объявляет — TMap<FGuid, FString> ClientToDisplayString;
70 Объявляет — TArray<FGuid> SortedClients = ClientView.GetOnlineClients();
71 Перебор — for (const FGuid& EndpointId : SortedClients)
73   Вызывает ClientToDisplayString.Add(EndpointId, GetClientDisplayString(ClientView, EndpointId, Option))
76 Вызывает SortedClients.Sort([&ClientToDisplayString](const FGuid& Left, const FGuid& Right) { return ClientToDisplayString[Left] < ClientToDisplayString[Right]; })
80 Возвращает SortedClients
```

<a id="sym-137944"></a>

## UE::MultiUserClient::Replication::GetSortedOnlineClients::__anon443902960202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientViewExtensions.cpp, строка 77 · function

```
UE::MultiUserClient::Replication::GetSortedOnlineClients::__anon443902960202(const FGuid& Left, const FGuid& Right)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [&ClientToDisplayString]
78 Возвращает ClientToDisplayString[Left] < ClientToDisplayString[Right]
```

<a id="sym-137945"></a>

## UE::MultiUserClient::Replication::GetClientDisplayString

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientViewExtensions.h, строка 27 · prototype

```
FString UE::MultiUserClient::Replication::GetClientDisplayString(const FUnifiedClientView & ClientView,const FGuid & ClientEndpointId,EDisplayStringOption Option=EDisplayStringOption::NameAndParentheses)
```

[Разбор связанной реализации](symbols-0138.md#sym-137938)

Комментарий исходника

```
@return Gets the display string to use for the given client; use it e.g. for search. Returns empty FString if the client is not found.
```

<a id="sym-137946"></a>

## UE::MultiUserClient::Replication::GetClientDisplayText

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientViewExtensions.h, строка 33 · prototype

```
FText UE::MultiUserClient::Replication::GetClientDisplayText(const FUnifiedClientView & ClientView,const FGuid & ClientEndpointId,EDisplayStringOption Option=EDisplayStringOption::NameAndParentheses)
```

[Разбор связанной реализации](symbols-0138.md#sym-137939)

Комментарий исходника

```
@return Gets the display text to use for displaying the given client. Returns empty FText if the client is not found.
```

<a id="sym-137947"></a>

## UE::MultiUserClient::Replication::GetParenthesesContent

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientViewExtensions.h, строка 40 · prototype

```
FText UE::MultiUserClient::Replication::GetParenthesesContent(const FUnifiedClientView & ClientView,const FGuid & ClientEndpointId)
```

[Разбор связанной реализации](symbols-0138.md#sym-137940)

Комментарий исходника

```
@return "You" or "Offline" depending on ClientEndpointId.
```

<a id="sym-137948"></a>

## UE::MultiUserClient::Replication::FindClientIdByStream

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientViewExtensions.h, строка 43 · prototype

```
TOptional<FGuid> UE::MultiUserClient::Replication::FindClientIdByStream(const FUnifiedClientView & ClientView,const ConcertSharedSlate::IReplicationStreamModel & SearchedStream)
```

[Разбор связанной реализации](symbols-0138.md#sym-137941)

Комментарий исходника

```
@return Endpoint ID of the client that has the given Stream.
```

<a id="sym-137949"></a>

## UE::MultiUserClient::Replication::GetSortedOnlineClients

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientViewExtensions.h, строка 46 · prototype

```
TArray<FGuid> UE::MultiUserClient::Replication::GetSortedOnlineClients(const FUnifiedClientView & ClientView,EDisplayStringOption Option=EDisplayStringOption::NameAndParentheses)
```

[Разбор связанной реализации](symbols-0138.md#sym-137943)

Комментарий исходника

```
@return Gets all online clients sorted by display name.
```

<a id="sym-137950"></a>

## UE::MultiUserClient::Replication::MakeOnlineThenOfflineClientInfoGetter

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientViewExtensions.h, строка 49 · function

```
ConcertSharedSlate::FGetOptionalClientInfo UE::MultiUserClient::Replication::MakeOnlineThenOfflineClientInfoGetter(const FUnifiedClientView & ClientView UE_LIFETIMEBOUND)
```

AST · строки 49–55

```
51 Возвращает ConcertSharedSlate::FGetOptionalClientInfo::CreateLambda([&ClientView](const FGuid& ClientEndpointId) { return ClientView.GetClientInfoByEndpoint(ClientEndpointId); })
```

<a id="sym-137951"></a>

## UE::MultiUserClient::Replication::MakeOnlineThenOfflineClientInfoGetter::__anon1adc8e3b0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientViewExtensions.h, строка 52 · function

```
UE::MultiUserClient::Replication::MakeOnlineThenOfflineClientInfoGetter::__anon1adc8e3b0102(const FGuid& ClientEndpointId)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [&ClientView]
53 Возвращает ClientView.GetClientInfoByEndpoint(ClientEndpointId)
```

<a id="sym-137952"></a>

## UE::MultiUserClient::Replication::MakeLocalAndOfflineParenthesesContentGetter

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientViewExtensions.h, строка 58 · function

```
ConcertSharedSlate::FGetClientParenthesesContent UE::MultiUserClient::Replication::MakeLocalAndOfflineParenthesesContentGetter(const FUnifiedClientView & ClientView UE_LIFETIMEBOUND)
```

AST · строки 58–64

```
60 Возвращает ConcertSharedSlate::FGetClientParenthesesContent::CreateLambda([&ClientView](const FGuid& ClientEndpointId) { return GetParenthesesContent(ClientView, ClientEndpointId); })
```

<a id="sym-137953"></a>

## UE::MultiUserClient::Replication::MakeLocalAndOfflineParenthesesContentGetter::__anon1adc8e3b0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedClientViewExtensions.h, строка 61 · function

```
UE::MultiUserClient::Replication::MakeLocalAndOfflineParenthesesContentGetter::__anon1adc8e3b0202(const FGuid& ClientEndpointId)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [&ClientView]
62 Возвращает GetParenthesesContent(ClientView, ClientEndpointId)
```

<a id="sym-137954"></a>

## UE::MultiUserClient::Replication::UnifiedStreamCache::HasNonOverlappingProperties

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.cpp, строка 13 · function

```
bool UE::MultiUserClient::Replication::UnifiedStreamCache::HasNonOverlappingProperties(const FSoftObjectPath & ObjectPath,const FConcertReplicatedObjectInfo & ObjectInfo,const FGlobalAuthorityCache & OnlineCache,FOnlineClientManager & OnlineClientManager)
```

AST · строки 13–39

```
20 Объявляет — TSet<FConcertPropertyChain> NonOverlappingProperties = ObjectInfo.PropertySelection.ReplicatedProperties;
22 Вызывает OnlineCache.ForEachClientWithObjectInStream(ObjectPath, [&ObjectPath, &OnlineClientManager, &NonOverlappingProperties](const FGuid& ClientId) { const FOnlineClient* Client = OnlineClientManager.FindClient(ClientId); const FConcertReplicatedObjectInfo* OnlineObjectInfo = Client ? Client->GetStreamSynchronizer().GetServerState().ReplicatedObjects.Find(ObjectPath) : nullptr; if (!ensure(OnlineObjectInfo)) { return EBreakBehavior::Continue; } NonOverlappingProperties = NonOverlappingProperties.Difference(OnlineObjectInfo->PropertySelection.ReplicatedProperties); return NonOverlappingProperties.IsEmpty() ? EBreakBehavior::Break : EBreakBehavior::Continue; })
38 Возвращает !NonOverlappingProperties.IsEmpty()
```

<a id="sym-137955"></a>

## UE::MultiUserClient::Replication::UnifiedStreamCache::HasNonOverlappingProperties::__anon03687d0c0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.cpp, строка 24 · function

```
UE::MultiUserClient::Replication::UnifiedStreamCache::HasNonOverlappingProperties::__anon03687d0c0102(const FGuid& ClientId)
```

Лямбда AST · строки 24–36

```
23 Захват лямбды — [&ObjectPath, &OnlineClientManager, &NonOverlappingProperties]
25 Объявляет — const FOnlineClient* Client = OnlineClientManager.FindClient(ClientId);
26 Объявляет — const FConcertReplicatedObjectInfo* OnlineObjectInfo = Client ? Client->GetStreamSynchronizer().GetServerState().ReplicatedObjects.Find(ObjectPath) : nullptr;
29 Если (!ensure(OnlineObjectInfo))
31   Возвращает EBreakBehavior::Continue
34 Записывает в NonOverlappingProperties значение NonOverlappingProperties.Difference(OnlineObjectInfo->PropertySelection.ReplicatedProperties)
35 Возвращает NonOverlappingProperties.IsEmpty() ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-137956"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::FUnifiedStreamCache

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.cpp, строка 44 · function

```
UE::MultiUserClient::Replication::FUnifiedStreamCache::FUnifiedStreamCache(FUnifiedClientView & InOwner,FOnlineClientManager & InOnlineClientManager,FOfflineClientManager & InOfflineClientManager)
```

AST · строки 44–55

```
49 Инициализирует — : Owner(InOwner) , OnlineClientManager(InOnlineClientManager) , OfflineClientManager(InOfflineClientManager)
53 Вызывает Owner.OnClientsChanged().AddRaw(this, &FUnifiedStreamCache::BroadcastOnCacheChanged)
54 Вызывает OnlineClientManager.GetAuthorityCache().OnCacheChanged().AddRaw(this, &FUnifiedStreamCache::OnOnlineCacheChanged)
```

<a id="sym-137957"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::~FUnifiedStreamCache

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.cpp, строка 57 · function

```
UE::MultiUserClient::Replication::FUnifiedStreamCache::~FUnifiedStreamCache()
```

AST · строки 57–61

```
59 Вызывает Owner.OnClientsChanged().RemoveAll(this)
60 Вызывает OnlineClientManager.GetAuthorityCache().OnCacheChanged().RemoveAll(this)
```

<a id="sym-137958"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::GetReplicationMapFor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.cpp, строка 63 · function

```
const FConcertObjectReplicationMap * UE::MultiUserClient::Replication::FUnifiedStreamCache::GetReplicationMapFor(const FGuid & ClientId) const
```

AST · строки 63–74

```
65 Если (const FOnlineClient* Client = OnlineClientManager.FindClient(ClientId))
67   Возвращает &Client->GetStreamSynchronizer().GetServerState()
69 Если (const FOfflineClient* Client = OfflineClientManager.FindClient(ClientId))
71   Возвращает &Client->GetPredictedStream().ReplicationMap
73 Возвращает nullptr
```

<a id="sym-137959"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::EnumerateClientsWithObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.cpp, строка 76 · function

```
void UE::MultiUserClient::Replication::FUnifiedStreamCache::EnumerateClientsWithObject(const FSoftObjectPath & ObjectPath,const TFunctionRef<EBreakBehavior (const FGuid & ClientId)> & Callback,EClientEnumerationMode Option) const
```

AST · строки 76–107

```
82 Объявляет — EBreakBehavior BreakBehavior = EBreakBehavior::Continue;
83 Объявляет — const FGlobalAuthorityCache& OnlineCache = OnlineClientManager.GetAuthorityCache();
84 Вызывает OnlineCache.ForEachClientWithObjectInStream(ObjectPath, [&BreakBehavior, &Callback](const FGuid& ClientId) { BreakBehavior = Callback(ClientId); return BreakBehavior; })
90 Если (BreakBehavior == EBreakBehavior::Break || Option == EClientEnumerationMode::SkipOfflineClients)
93   Завершает вызов без значения
96 Объявляет — const bool bShouldCheckNonOverlapping = Option == EClientEnumerationMode::SkipOfflineClientsThatFullyOverlapWithOnlineClients;
97 Вызывает OfflineClientManager.ForEachClient( [this, &ObjectPath, &Callback, bShouldCheckNonOverlapping, &OnlineCache](const FOfflineClient& Client) { const FConcertReplicatedObjectInfo* ObjectInfo = Client.GetPredictedStream().ReplicationMap.ReplicatedObjects.Find(ObjectPath); const bool bContainsObject = ObjectInfo != nullptr; const bool bShouldListObject = bContainsObject && (!bShouldCheckNonOverlapping || UnifiedStreamCache::HasNonOverlappingProperties(ObjectPath, *ObjectInfo, OnlineCache, OnlineClientManager)); return bShouldListObject ? Callback(Client.GetLastAssociatedEndpoint()) : EBreakBehavior::Continue; })
```

<a id="sym-137960"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::EnumerateClientsWithObject::__anon03687d0c0202

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.cpp, строка 85 · function

```
UE::MultiUserClient::Replication::FUnifiedStreamCache::EnumerateClientsWithObject::__anon03687d0c0202(const FGuid& ClientId)
```

Лямбда AST · строки 85–88

```
84 Захват лямбды — [&BreakBehavior, &Callback]
86 Записывает в BreakBehavior значение Callback(ClientId)
87 Возвращает BreakBehavior
```

<a id="sym-137961"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::EnumerateClientsWithObject::__anon03687d0c0302

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.cpp, строка 99 · function

```
UE::MultiUserClient::Replication::FUnifiedStreamCache::EnumerateClientsWithObject::__anon03687d0c0302(const FOfflineClient& Client)
```

Лямбда AST · строки 99–106

```
98 Захват лямбды — [this, &ObjectPath, &Callback, bShouldCheckNonOverlapping, &OnlineCache]
100 Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = Client.GetPredictedStream().ReplicationMap.ReplicatedObjects.Find(ObjectPath);
101 Объявляет — const bool bContainsObject = ObjectInfo != nullptr;
102 Объявляет — const bool bShouldListObject = bContainsObject && (!bShouldCheckNonOverlapping || UnifiedStreamCache::HasNonOverlappingProperties(ObjectPath, *ObjectInfo, OnlineCache, OnlineClientManager));
105 Возвращает bShouldListObject ? Callback(Client.GetLastAssociatedEndpoint()) : EBreakBehavior::Continue
```

<a id="sym-137962"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::EnumerateClientsWithObjectAndProperty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.cpp, строка 109 · function

```
void UE::MultiUserClient::Replication::FUnifiedStreamCache::EnumerateClientsWithObjectAndProperty(const FSoftObjectPath & ObjectPath,const FConcertPropertyChain & Property,const TFunctionRef<EBreakBehavior (const FGuid & ClientId)> & Callback,EClientEnumerationMode Option) const
```

AST · строки 109–156

```
116 Объявляет — EBreakBehavior BreakBehavior = EBreakBehavior::Continue;
117 Объявляет — bool bEncounteredOnlineClient = false;
118 Объявляет — const FGlobalAuthorityCache& OnlineCache = OnlineClientManager.GetAuthorityCache();
119 Вызывает OnlineCache.ForEachClientWithObjectInStream(ObjectPath, [this, &ObjectPath, &Property, &Callback, &BreakBehavior, &bEncounteredOnlineClient](const FGuid& ClientId) { const FOnlineClient* Client = OnlineClientManager.FindClient(ClientId); if (!Client) { return EBreakBehavior::Continue; } const FConcertReplicatedObjectInfo* ObjectInfo = Client->GetStreamSynchronizer().GetServerState().ReplicatedObjects.Find(ObjectPath); const bool bShouldInvoke = ObjectInfo && ObjectInfo->PropertySelection.ReplicatedProperties.Contains(Property); if (!bShouldInvoke) { return EBreakBehavior::Continue; } bEncounteredOnlineClient = true; BreakBehavior = Callback(ClientId); return BreakBehavior; } )
141 Если (BreakBehavior == EBreakBehavior::Break || Option == EClientEnumerationMode::SkipOfflineClients // If there is an online client, the offline clients are not supposed to be displayed because the caller requested no property overlaps. || (Option == EClientEnumerationMode::SkipOfflineClientsThatFullyOverlapWithOnlineClients && bEncounteredOnlineClient))
146   Завершает вызов без значения
149 Вызывает OfflineClientManager.ForEachClient( [this, &ObjectPath, &Callback](const FOfflineClient& Client) { const FConcertReplicatedObjectInfo* ObjectInfo = Client.GetPredictedStream().ReplicationMap.ReplicatedObjects.Find(ObjectPath); const bool bContainsObject = ObjectInfo != nullptr; return bContainsObject ? Callback(Client.GetLastAssociatedEndpoint()) : EBreakBehavior::Continue; })
```

<a id="sym-137963"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::EnumerateClientsWithObjectAndProperty::__anon03687d0c0402

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.cpp, строка 121 · function

```
UE::MultiUserClient::Replication::FUnifiedStreamCache::EnumerateClientsWithObjectAndProperty::__anon03687d0c0402(const FGuid& ClientId)
```

Лямбда AST · строки 121–138

```
120 Захват лямбды — [this, &ObjectPath, &Property, &Callback, &BreakBehavior, &bEncounteredOnlineClient]
122 Объявляет — const FOnlineClient* Client = OnlineClientManager.FindClient(ClientId);
123 Если (!Client)
125   Возвращает EBreakBehavior::Continue
128 Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = Client->GetStreamSynchronizer().GetServerState().ReplicatedObjects.Find(ObjectPath);
129 Объявляет — const bool bShouldInvoke = ObjectInfo && ObjectInfo->PropertySelection.ReplicatedProperties.Contains(Property);
130 Если (!bShouldInvoke)
132   Возвращает EBreakBehavior::Continue
135 Записывает в bEncounteredOnlineClient значение true
136 Записывает в BreakBehavior значение Callback(ClientId)
137 Возвращает BreakBehavior
```

<a id="sym-137964"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::EnumerateClientsWithObjectAndProperty::__anon03687d0c0502

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.cpp, строка 151 · function

```
UE::MultiUserClient::Replication::FUnifiedStreamCache::EnumerateClientsWithObjectAndProperty::__anon03687d0c0502(const FOfflineClient& Client)
```

Лямбда AST · строки 151–155

```
150 Захват лямбды — [this, &ObjectPath, &Callback]
152 Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = Client.GetPredictedStream().ReplicationMap.ReplicatedObjects.Find(ObjectPath);
153 Объявляет — const bool bContainsObject = ObjectInfo != nullptr;
154 Возвращает bContainsObject ? Callback(Client.GetLastAssociatedEndpoint()) : EBreakBehavior::Continue
```

<a id="sym-137965"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::FUnifiedStreamCache

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.h, строка 35 · prototype

```
UE::MultiUserClient::Replication::FUnifiedStreamCache::FUnifiedStreamCache(FUnifiedClientView & InOwner UE_LIFETIMEBOUND,FOnlineClientManager & InOnlineClientManager UE_LIFETIMEBOUND,FOfflineClientManager & InOfflineClientManager UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-137966"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::~FUnifiedStreamCache

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.h, строка 40 · prototype

```
UE::MultiUserClient::Replication::FUnifiedStreamCache::~FUnifiedStreamCache()
```

[Разбор связанной реализации](symbols-0138.md#sym-137957)

<a id="sym-137967"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::GetReplicationMapFor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.h, строка 43 · prototype

```
const FConcertObjectReplicationMap * UE::MultiUserClient::Replication::FUnifiedStreamCache::GetReplicationMapFor(const FGuid & ClientId) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137958)

Комментарий исходника

```
@return Gets the replication map for the specified client.
```

<a id="sym-137968"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::EnumerateClientsWithObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.h, строка 49 · prototype

```
void UE::MultiUserClient::Replication::FUnifiedStreamCache::EnumerateClientsWithObject(const FSoftObjectPath & ObjectPath,const TFunctionRef<EBreakBehavior (const FGuid & ClientId)> & Callback,EClientEnumerationMode Option=EClientEnumerationMode::SkipOfflineClientsThatFullyOverlapWithOnlineClients) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137959)

Комментарий исходника

```
Lists out all clients that have ObjectPath registered in their stream.
Does not mean that they have authority over it.
```

<a id="sym-137969"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::EnumerateClientsWithObjectAndProperty

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.h, строка 59 · prototype

```
void UE::MultiUserClient::Replication::FUnifiedStreamCache::EnumerateClientsWithObjectAndProperty(const FSoftObjectPath & ObjectPath,const FConcertPropertyChain & Property,const TFunctionRef<EBreakBehavior (const FGuid & ClientId)> & Callback,EClientEnumerationMode Option=EClientEnumerationMode::SkipOfflineClientsThatFullyOverlapWithOnlineClients) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137962)

Комментарий исходника

```
Lists out all clients that have ObjectPath with Property assigned to it registered in their stream.
Does not mean that they have authority over it.
```

<a id="sym-137970"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::OnCacheChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.h, строка 67 · function

```
FSimpleMulticastDelegate & UE::MultiUserClient::Replication::FUnifiedStreamCache::OnCacheChanged()
```

Границы Ctags · строки 67–67

```
67 Возвращает OnCacheChangedDelegate
```

<a id="sym-137971"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::OnOnlineCacheChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.h, строка 78 · function

```
void UE::MultiUserClient::Replication::FUnifiedStreamCache::OnOnlineCacheChanged(const FGuid &) const
```

Передаёт управление BroadcastOnCacheChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает BroadcastOnCacheChanged()
```

<a id="sym-137972"></a>

## UE::MultiUserClient::Replication::FUnifiedStreamCache::BroadcastOnCacheChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Client/UnifiedStreamCache.h, строка 79 · function

```
void UE::MultiUserClient::Replication::FUnifiedStreamCache::BroadcastOnCacheChanged() const
```

Передаёт управление OnCacheChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает OnCacheChangedDelegate.Broadcast()
```

<a id="sym-137973"></a>

## UE::MultiUserClient::Replication::FToken::Make

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/IToken.h, строка 23 · function

```
TSharedRef<FToken> UE::MultiUserClient::Replication::FToken::Make()
```

AST · строки 23–23

```
23 Возвращает MakeShared<FToken>()
```

<a id="sym-137974"></a>

## UE::MultiUserClient::Replication::FAnalyticsHandler::FAnalyticsHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/AnalyticsHandler.cpp, строка 11 · function

```
UE::MultiUserClient::Replication::FAnalyticsHandler::FAnalyticsHandler(IConcertClient & InClient,FOnlineClientManager & InOnlineClientManager)
```

AST · строки 11–17

```
12 Инициализирует — : Client(InClient) , OnlineClientManager(InOnlineClientManager)
16 Вызывает OnlineClientManager.OnPostRemoteClientAdded().AddRaw(this, &FAnalyticsHandler::OnClientAdded)
```

<a id="sym-137975"></a>

## UE::MultiUserClient::Replication::FAnalyticsHandler::~FAnalyticsHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/AnalyticsHandler.cpp, строка 18 · function

```
UE::MultiUserClient::Replication::FAnalyticsHandler::~FAnalyticsHandler()
```

AST · строки 18–27

```
20 Вызывает OnlineClientManager.OnPostRemoteClientAdded().RemoveAll(this)
21 Вызывает OnlineClientManager.ForEachClient( [this](FOnlineClient& OnlineClient) { OnlineClient.OnModelChanged().RemoveAll(this); return EBreakBehavior::Continue; })
```

<a id="sym-137976"></a>

## UE::MultiUserClient::Replication::FAnalyticsHandler::~FAnalyticsHandler::__anonc0180b1b0102

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/AnalyticsHandler.cpp, строка 23 · function

```
UE::MultiUserClient::Replication::FAnalyticsHandler::~FAnalyticsHandler::__anonc0180b1b0102(FOnlineClient& OnlineClient)
```

Лямбда AST · строки 23–26

```
22 Захват лямбды — [this]
24 Вызывает OnlineClient.OnModelChanged().RemoveAll(this)
25 Возвращает EBreakBehavior::Continue
```

<a id="sym-137977"></a>

## UE::MultiUserClient::Replication::FAnalyticsHandler::OnClientContentChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/AnalyticsHandler.cpp, строка 29 · function

```
void UE::MultiUserClient::Replication::FAnalyticsHandler::OnClientContentChanged()
```

AST · строки 29–48

```
31 Если (!bSentReplicationAnalyticsData)
33   Если (!FEngineAnalytics::IsAvailable())
35     Завершает вызов без значения
38   Объявляет — TSharedPtr<IConcertClientSession> CurrentSession = Client.GetCurrentSession();
39   Вызывает check(CurrentSession.IsValid())
41   Объявляет — const FConcertSessionInfo& SessionInfo = CurrentSession->GetSessionInfo();
42   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
43   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("SessionID"), SessionInfo.SessionId.ToString()))
45   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Usage.MultiUser.ReplicationUsed"), EventAttributes)
46   Записывает в bSentReplicationAnalyticsData значение true
```

<a id="sym-137978"></a>

## UE::MultiUserClient::Replication::FAnalyticsHandler::OnClientAdded

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/AnalyticsHandler.cpp, строка 50 · function

```
void UE::MultiUserClient::Replication::FAnalyticsHandler::OnClientAdded(FRemoteClient & InRemoteClient)
```

AST · строки 50–53

```
52 Вызывает InRemoteClient.OnModelChanged().AddRaw(this, &FAnalyticsHandler::OnClientContentChanged)
```

<a id="sym-137979"></a>

## UE::MultiUserClient::Replication::FAnalyticsHandler::FAnalyticsHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/AnalyticsHandler.h, строка 21 · prototype

```
UE::MultiUserClient::Replication::FAnalyticsHandler::FAnalyticsHandler(IConcertClient & InClient UE_LIFETIMEBOUND,FOnlineClientManager & InReplicationClientManager UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-137980"></a>

## UE::MultiUserClient::Replication::FAnalyticsHandler::~FAnalyticsHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/AnalyticsHandler.h, строка 23 · prototype

```
UE::MultiUserClient::Replication::FAnalyticsHandler::~FAnalyticsHandler()
```

[Разбор связанной реализации](symbols-0138.md#sym-137975)

<a id="sym-137981"></a>

## UE::MultiUserClient::Replication::FAnalyticsHandler::OnClientAdded

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/AnalyticsHandler.h, строка 33 · prototype

```
void UE::MultiUserClient::Replication::FAnalyticsHandler::OnClientAdded(FRemoteClient & InRemoteClient)
```

[Разбор связанной реализации](symbols-0138.md#sym-137978)

Комментарий исходника

```
Called when a remote client joins.
```

<a id="sym-137982"></a>

## UE::MultiUserClient::Replication::FAnalyticsHandler::OnClientContentChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/AnalyticsHandler.h, строка 36 · prototype

```
void UE::MultiUserClient::Replication::FAnalyticsHandler::OnClientContentChanged()
```

[Разбор связанной реализации](symbols-0138.md#sym-137977)

Комментарий исходника

```
Called when remote client changes the replication model.
```

<a id="sym-137983"></a>

## UE::MultiUserClient::Replication::FChangeLevelHandler::FChangeLevelHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/ChangeLevelHandler.cpp, строка 14 · function

```
UE::MultiUserClient::Replication::FChangeLevelHandler::FChangeLevelHandler(IConcertSyncClient & Client,ConcertSharedSlate::IEditableReplicationStreamModel & UpdatedModel)
```

AST · строки 14–26

```
18 Инициализирует — : Client(Client) , UpdatedModel(UpdatedModel)
21 Если (ensure(GEngine))
23   Вызывает GEngine->OnWorldDestroyed().AddRaw(this, &FChangeLevelHandler::OnWorldDestroyed)
24   Вызывает GEngine->OnWorldAdded().AddRaw(this, &FChangeLevelHandler::OnWorldAdded)
```

<a id="sym-137984"></a>

## UE::MultiUserClient::Replication::FChangeLevelHandler::~FChangeLevelHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/ChangeLevelHandler.cpp, строка 28 · function

```
UE::MultiUserClient::Replication::FChangeLevelHandler::~FChangeLevelHandler()
```

AST · строки 28–35

```
30 Если (GEngine)
32   Вызывает GEngine->OnWorldDestroyed().RemoveAll(this)
33   Вызывает GEngine->OnWorldAdded().RemoveAll(this)
```

<a id="sym-137985"></a>

## UE::MultiUserClient::Replication::FChangeLevelHandler::OnWorldDestroyed

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/ChangeLevelHandler.cpp, строка 37 · function

```
void UE::MultiUserClient::Replication::FChangeLevelHandler::OnWorldDestroyed(UWorld * World)
```

AST · строки 37–44

```
39 Если (IsValidWorldType(World) && !IsConcertHotReloadingWorld())
42   Записывает в PreviousWorldPath значение FSoftObjectPath(World)
```

<a id="sym-137986"></a>

## UE::MultiUserClient::Replication::FChangeLevelHandler::OnWorldAdded

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/ChangeLevelHandler.cpp, строка 46 · function

```
void UE::MultiUserClient::Replication::FChangeLevelHandler::OnWorldAdded(UWorld * World) const
```

AST · строки 46–54

```
48 Если (IsValidWorldType(World) && !IsConcertHotReloadingWorld() // If user reloaded the same map - keep around all settings && PreviousWorldPath != World)
52   Вызывает UpdatedModel.Clear()
```

<a id="sym-137987"></a>

## UE::MultiUserClient::Replication::FChangeLevelHandler::IsConcertHotReloadingWorld

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/ChangeLevelHandler.cpp, строка 56 · function

```
bool UE::MultiUserClient::Replication::FChangeLevelHandler::IsConcertHotReloadingWorld() const
```

AST · строки 56–62

```
58 Объявляет — const TSharedPtr<IConcertClientWorkspace>& Workspace = Client.GetWorkspace();
59 Объявляет — const FName PackagePath = PreviousWorldPath.GetLongPackageFName();
60 Объявляет — const bool bIsReloadingWorld = Workspace && Workspace->IsReloadingPackage(PackagePath);
61 Возвращает bIsReloadingWorld
```

<a id="sym-137988"></a>

## UE::MultiUserClient::Replication::FChangeLevelHandler::IsValidWorldType

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/ChangeLevelHandler.cpp, строка 64 · function

```
bool UE::MultiUserClient::Replication::FChangeLevelHandler::IsValidWorldType(UWorld * World) const
```

Результат определяет оператор == для левого операнда World->WorldType и правого операнда EWorldType::Editor.

AST · строки 64–67

```
66 Возвращает World->WorldType == EWorldType::Editor
```

<a id="sym-137989"></a>

## UE::MultiUserClient::Replication::FChangeLevelHandler::FChangeLevelHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/ChangeLevelHandler.h, строка 28 · prototype

```
UE::MultiUserClient::Replication::FChangeLevelHandler::FChangeLevelHandler(IConcertSyncClient & Client UE_LIFETIMEBOUND,ConcertSharedSlate::IEditableReplicationStreamModel & UpdatedModel UE_LIFETIMEBOUND)
```

Комментарий исходника

```
@param Client The Concert client. Used to get the workspace for checking against hot reloading. The caller ensures that it outlives the constructed object.
@param UpdatedModel The client model to update when the local editor changes maps. The caller ensures that it outlives the constructed object.
```

<a id="sym-137990"></a>

## UE::MultiUserClient::Replication::FChangeLevelHandler::~FChangeLevelHandler

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/ChangeLevelHandler.h, строка 29 · prototype

```
UE::MultiUserClient::Replication::FChangeLevelHandler::~FChangeLevelHandler()
```

[Разбор связанной реализации](symbols-0138.md#sym-137984)

<a id="sym-137991"></a>

## UE::MultiUserClient::Replication::FChangeLevelHandler::OnWorldDestroyed

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/ChangeLevelHandler.h, строка 41 · prototype

```
void UE::MultiUserClient::Replication::FChangeLevelHandler::OnWorldDestroyed(UWorld * World)
```

[Разбор связанной реализации](symbols-0138.md#sym-137985)

<a id="sym-137992"></a>

## UE::MultiUserClient::Replication::FChangeLevelHandler::OnWorldAdded

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/ChangeLevelHandler.h, строка 42 · prototype

```
void UE::MultiUserClient::Replication::FChangeLevelHandler::OnWorldAdded(UWorld * World) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137986)

<a id="sym-137993"></a>

## UE::MultiUserClient::Replication::FChangeLevelHandler::IsConcertHotReloadingWorld

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/ChangeLevelHandler.h, строка 50 · prototype

```
bool UE::MultiUserClient::Replication::FChangeLevelHandler::IsConcertHotReloadingWorld() const
```

[Разбор связанной реализации](symbols-0138.md#sym-137987)

Комментарий исходника

```
Hot reload: When a remote user saves the world, Concert will reload the world's package on the other clients.
In that case, a temporary world called "Untitled" is created. During hot reload, OnWorldDestroyed and OnWorldAdded calls should be ignored.

@return Whether concert is hot reloading the currently open world.
```

<a id="sym-137994"></a>

## UE::MultiUserClient::Replication::FChangeLevelHandler::IsValidWorldType

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/ChangeLevelHandler.h, строка 51 · prototype

```
bool UE::MultiUserClient::Replication::FChangeLevelHandler::IsValidWorldType(UWorld * World) const
```

[Разбор связанной реализации](symbols-0138.md#sym-137988)

<a id="sym-137995"></a>

## UE::MultiUserClient::Replication::DetailRowExtensionHandler::GetOwningStruct

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 26 · function

```
UStruct * UE::MultiUserClient::Replication::DetailRowExtensionHandler::GetOwningStruct(const FPropertyInfo & LeafPropertyInfo)
```

AST · строки 26–30

```
28 Объявляет — const FProperty* LeafProperty = LeafPropertyInfo.Property.Get();
29 Возвращает LeafProperty ? Cast<UStruct>(LeafProperty->GetOwnerUObject()) : nullptr
```

<a id="sym-137996"></a>

## UE::MultiUserClient::Replication::DetailRowExtensionHandler::FindIndexOfRootPropertyOfLeafmostObject

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 32 · function

```
int32 UE::MultiUserClient::Replication::DetailRowExtensionHandler::FindIndexOfRootPropertyOfLeafmostObject(const FPropertyPath & PropertyPath)
```

AST · строки 32–44

```
34 Объявляет — UObject* LeafOwningObject = GetOwningStruct(PropertyPath.GetLeafMostProperty());
35 Цикл — for (int32 i = 0; i < PropertyPath.GetNumProperties(); ++i)
37   Объявляет — UObject* CurrentObject = GetOwningStruct(PropertyPath.GetPropertyInfo(i));
38   Если (CurrentObject == LeafOwningObject)
40     Возвращает i
43 Возвращает INDEX_NONE
```

<a id="sym-137997"></a>

## UE::MultiUserClient::Replication::DetailRowExtensionHandler::FPathInfo::IsValid

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 51 · function

```
bool UE::MultiUserClient::Replication::DetailRowExtensionHandler::FPathInfo::IsValid() const
```

Результат определяет оператор != для левого операнда LeafClass и правого операнда nullptr.

AST · строки 51–51

```
51 Возвращает LeafClass != nullptr
```

<a id="sym-137998"></a>

## UE::MultiUserClient::Replication::DetailRowExtensionHandler::GetPropertyPath

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 66 · function

```
FPathInfo UE::MultiUserClient::Replication::DetailRowExtensionHandler::GetPropertyPath(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 66–119

```
68 Объявляет — FPathInfo Result;
70 Объявляет — const TSharedPtr<FPropertyPath> PropertyPath = PropertyHandle ? PropertyHandle->CreateFPropertyPath() : nullptr;
71 Если (!PropertyPath || PropertyPath->GetNumProperties() == 0)
73   Возвращает Result
96 Объявляет — const int32 StartIndex = FindIndexOfRootPropertyOfLeafmostObject(*PropertyPath);
97 Если (const bool bIsInvalidIndex = StartIndex < 0 || StartIndex >= PropertyPath->GetNumProperties())
99   Возвращает Result
102 Объявляет — UStruct* LeafObject = GetOwningStruct(PropertyPath->GetPropertyInfo(StartIndex));
103 Вызывает checkf(LeafObject, TEXT("Valid StartIndex was returned but the corresponding UObject is invalid!"))
104 Записывает в Result.LeafClass значение LeafObject
106 Цикл — for (int32 i = StartIndex; i < PropertyPath->GetNumProperties(); ++i)
108   Если (FProperty* Property = PropertyPath->GetPropertyInfo(i).Property.Get(); ensure(Property))
110     Вызывает Result.Path.Add(Property->GetFName())
112   Иначе
114     Возвращает {}
118 Возвращает Result
```

<a id="sym-137999"></a>

## UE::MultiUserClient::Replication::DetailRowExtensionHandler::SetMinimumRightColumnWidth

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 121 · function

```
void UE::MultiUserClient::Replication::DetailRowExtensionHandler::SetMinimumRightColumnWidth(bool bIsConnectedToReplication)
```

AST · строки 121–136

```
123 Объявляет — const FName DetailsTabIdentifiers[] = { "LevelEditorSelectionDetails", "LevelEditorSelectionDetails2", "LevelEditorSelectionDetails3", "LevelEditorSelectionDetails4" };
126 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
127 Перебор — for (const FName& DetailsTabIdentifier : DetailsTabIdentifiers)
129   Если (const TSharedPtr<IDetailsView> DetailsView = PropertyEditor.FindDetailView(DetailsTabIdentifier))
131     Объявляет — const float DeltaChang = bIsConnectedToReplication ? 22 : -22;
132     Вызывает DetailsView->SetRightColumnMinWidth(DetailsView->GetRightColumnMinWidth() + DeltaChang)
133     Вызывает DetailsView->ForceRefresh()
```

<a id="sym-138000"></a>

## UE::MultiUserClient::Replication::DetailRowExtensionHandler::OnConnectionStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/Private/Replication/Misc/DetailRowExtensionHandler.cpp, строка 138 · function

```
void UE::MultiUserClient::Replication::DetailRowExtensionHandler::OnConnectionStateChanged(EMultiUserReplicationConnectionState NewState)
```

AST · строки 138–142

```
140 Объявляет — const bool bIsConnected = NewState == EMultiUserReplicationConnectionState::Connected;
141 Вызывает SetMinimumRightColumnWidth(bIsConnected)
```

