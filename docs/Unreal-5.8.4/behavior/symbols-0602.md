# Записи 601001–602000

[По модулям](README.md) · [Предыдущий том](symbols-0601.md) · [Следующий том](symbols-0603.md)

<a id="sym-601001"></a>

## UCommonUIActionRouterBase::HandleSlateFocusChanging

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 201 · prototype

```
UE_API void UCommonUIActionRouterBase::HandleSlateFocusChanging(const FFocusEvent & FocusEvent,const FWeakWidgetPath & OldFocusedWidgetPath,const TSharedPtr<SWidget> & OldFocusedWidget,const FWidgetPath & NewFocusedWidgetPath,const TSharedPtr<SWidget> & NewFocusedWidget)
```

[Разбор связанной реализации](symbols-0600.md#sym-599565)

<a id="sym-601002"></a>

## UCommonUIActionRouterBase::HandlePostGarbageCollect

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 203 · prototype

```
UE_API void UCommonUIActionRouterBase::HandlePostGarbageCollect()
```

[Разбор связанной реализации](symbols-0600.md#sym-599566)

<a id="sym-601003"></a>

## UCommonUIActionRouterBase::HandleVirtualPointerEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 204 · prototype

```
UE_API void UCommonUIActionRouterBase::HandleVirtualPointerEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0600.md#sym-599567)

<a id="sym-601004"></a>

## UCommonUIActionRouterBase::GetActionDomainTable

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 206 · prototype

```
UE_API const UCommonInputActionDomainTable * UCommonUIActionRouterBase::GetActionDomainTable() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599568)

<a id="sym-601005"></a>

## UCommonUIActionRouterBase::ProcessInputOnActionDomains

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 207 · prototype

```
UE_API bool UCommonUIActionRouterBase::ProcessInputOnActionDomains(ECommonInputMode ActiveInputMode,FKey Key,EInputEvent InputEvent,int32 UserIndex) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599569)

<a id="sym-601006"></a>

## UCommonUIActionRouterBase::ProcessHoldInputOnActionDomains

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 208 · prototype

```
UE_API EProcessHoldActionResult UCommonUIActionRouterBase::ProcessHoldInputOnActionDomains(ECommonInputMode ActiveInputMode,FKey Key,EInputEvent InputEvent,int32 UserIndex) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599570)

<a id="sym-601007"></a>

## UCommonUIActionRouterBase::GetGameplayTagsForInputMode

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 209 · prototype

```
UE_API FGameplayTagContainer UCommonUIActionRouterBase::GetGameplayTagsForInputMode(const ECommonInputMode Mode) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599571)

<a id="sym-601008"></a>

## UCommonUIActionRouterBase::DebugDumpActionDomainRootNodes

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 211 · prototype

```
void UCommonUIActionRouterBase::DebugDumpActionDomainRootNodes(int32 UserIndex,int32 ControllerId,bool bIncludeActions,bool bIncludeChildren,bool bIncludeInactive) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599572)

<a id="sym-601009"></a>

## UCommonUIActionRouterBase::FPendingWidgetRegistration::FPreprocessorRegistration::operator ==

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 223 · function

```
bool UCommonUIActionRouterBase::FPendingWidgetRegistration::FPreprocessorRegistration::operator ==(const TSharedRef<IInputProcessor> & OtherPreprocessor) const
```

Результат определяет оператор == для левого операнда Preprocessor и правого операнда OtherPreprocessor.

AST · строки 223–223

```
223 Возвращает Preprocessor == OtherPreprocessor
```

<a id="sym-601010"></a>

## UCommonUIActionRouterBase::FPendingWidgetRegistration::operator ==

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 232 · function

```
bool UCommonUIActionRouterBase::FPendingWidgetRegistration::operator ==(const UWidget * OtherWidget) const
```

AST · строки 232–232

```
232 Возвращает OtherWidget == Widget.Get()
```

<a id="sym-601011"></a>

## UCommonUIActionRouterBase::FPendingWidgetRegistration::operator ==

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 233 · function

```
bool UCommonUIActionRouterBase::FPendingWidgetRegistration::operator ==(const UWidget & OtherWidget) const
```

AST · строки 233–233

```
233 Возвращает &OtherWidget == Widget.Get()
```

<a id="sym-601012"></a>

## UCommonUIActionRouterBase::FPendingWidgetRegistration::FPendingWidgetRegistration

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 236 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UCommonUIActionRouterBase::FPendingWidgetRegistration::FPendingWidgetRegistration()
```

Явное объявление · строки 236–236

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-601013"></a>

## UCommonUIActionRouterBase::FPendingWidgetRegistration::FPendingWidgetRegistration

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 237 · prototype

```
UCommonUIActionRouterBase::FPendingWidgetRegistration::FPendingWidgetRegistration(const FPendingWidgetRegistration &)
```

Явное объявление · строки 237–237

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-601014"></a>

## UCommonUIActionRouterBase::GetOrCreatePendingRegistration

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 240 · prototype

```
UE_API FPendingWidgetRegistration & UCommonUIActionRouterBase::GetOrCreatePendingRegistration(const UWidget & Widget)
```

[Разбор связанной реализации](symbols-0600.md#sym-599592)

<a id="sym-601015"></a>

## UCommonUIActionRouterBase::FActionDomainSortedRootList::GetRootList

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 272 · function

```
TArray<FActivatableTreeRootRef> & UCommonUIActionRouterBase::FActionDomainSortedRootList::GetRootList()
```

Границы Ctags · строки 272–275

```
274 Возвращает RootList
```

<a id="sym-601016"></a>

## UCommonUIActionRouterBase::FActionDomainSortedRootList::GetRootList

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 276 · function

```
const TArray<FActivatableTreeRootRef> & UCommonUIActionRouterBase::FActionDomainSortedRootList::GetRootList() const
```

Границы Ctags · строки 276–279

```
278 Возвращает RootList
```

<a id="sym-601017"></a>

## UCommonUIActionRouterBase::FActionDomainSortedRootList::Add

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 282 · prototype

```
void UCommonUIActionRouterBase::FActionDomainSortedRootList::Add(FActivatableTreeRootRef RootNode)
```

[Разбор связанной реализации](symbols-0600.md#sym-599606)

Комментарий исходника

```
Inserts RootNode into RootList based on its paint layer
```

<a id="sym-601018"></a>

## UCommonUIActionRouterBase::FActionDomainSortedRootList::Remove

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 285 · prototype

```
int32 UCommonUIActionRouterBase::FActionDomainSortedRootList::Remove(FActivatableTreeRootRef RootNode)
```

[Разбор связанной реализации](symbols-0600.md#sym-599607)

Комментарий исходника

```
Trivial removal
```

<a id="sym-601019"></a>

## UCommonUIActionRouterBase::FActionDomainSortedRootList::Contains

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 288 · prototype

```
bool UCommonUIActionRouterBase::FActionDomainSortedRootList::Contains(FActivatableTreeRootRef RootNode) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599608)

Комментарий исходника

```
Trivial Contains check
```

<a id="sym-601020"></a>

## UCommonUIActionRouterBase::FActionDomainSortedRootList::Sort

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 290 · prototype

```
void UCommonUIActionRouterBase::FActionDomainSortedRootList::Sort()
```

[Разбор связанной реализации](symbols-0600.md#sym-599609)

<a id="sym-601021"></a>

## UCommonUIActionRouterBase::FActionDomainSortedRootList::DebugDumpRootList

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIActionRouterBase.h, строка 293 · prototype

```
void UCommonUIActionRouterBase::FActionDomainSortedRootList::DebugDumpRootList(FString & OutputStr,bool bIncludeActions,bool bIncludeChildren,bool bIncludeInactive) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599611)

Комментарий исходника

```
Needed for debug purposes
```

<a id="sym-601022"></a>

## FUIActionKeyMapping::FUIActionKeyMapping

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputSettings.h, строка 21 · function

```
FUIActionKeyMapping::FUIActionKeyMapping()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-601023"></a>

## FUIActionKeyMapping::FUIActionKeyMapping

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputSettings.h, строка 22 · function

```
FUIActionKeyMapping::FUIActionKeyMapping(FKey InKey,float InHoldTime,float InHoldRollbackTime)
```

AST · строки 22–26

```
23 Инициализирует — : Key(InKey) , HoldTime(InHoldTime) , HoldRollbackTime(InHoldRollbackTime)
26 Пустое тело функции.
```

<a id="sym-601024"></a>

## FUIInputAction::HasAnyHoldMappings

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputSettings.h, строка 62 · prototype

```
UE_API bool FUIInputAction::HasAnyHoldMappings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-601025"></a>

## FCommonAnalogCursorSettings::FCommonAnalogCursorSettings

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputSettings.h, строка 107 · function

```
FCommonAnalogCursorSettings::FCommonAnalogCursorSettings()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-601026"></a>

## FCommonAnalogCursorSettings::operator =

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputSettings.h, строка 109 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FCommonAnalogCursorSettings & FCommonAnalogCursorSettings::operator =(const FCommonAnalogCursorSettings &)
```

Явное объявление · строки 109–109

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-601027"></a>

## UCommonUIInputSettings::Get

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputSettings.h, строка 120 · prototype

```
const UCommonUIInputSettings & UCommonUIInputSettings::Get()
```

[Разбор связанной реализации](symbols-0600.md#sym-599612)

<a id="sym-601028"></a>

## UCommonUIInputSettings::PostInitProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputSettings.h, строка 122 · prototype

```
void UCommonUIInputSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0600.md#sym-599613)

<a id="sym-601029"></a>

## UCommonUIInputSettings::GetUIActionProcessingPriority

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputSettings.h, строка 124 · function

```
int32 UCommonUIInputSettings::GetUIActionProcessingPriority() const
```

AST · строки 124–124

```
124 Возвращает UIActionProcessingPriority
```

<a id="sym-601030"></a>

## UCommonUIInputSettings::FindAction

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputSettings.h, строка 125 · prototype

```
const FUIInputAction * UCommonUIInputSettings::FindAction(FUIActionTag ActionTag) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599614)

<a id="sym-601031"></a>

## UCommonUIInputSettings::GetUIInputActions

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputSettings.h, строка 126 · function

```
const TArray<FUIInputAction> & UCommonUIInputSettings::GetUIInputActions() const
```

Границы Ctags · строки 126–126

```
126 Возвращает InputActions
```

<a id="sym-601032"></a>

## UCommonUIInputSettings::GetAnalogCursorSettings

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputSettings.h, строка 127 · function

```
const FCommonAnalogCursorSettings & UCommonUIInputSettings::GetAnalogCursorSettings() const
```

Границы Ctags · строки 127–127

```
127 Возвращает AnalogCursorSettings
```

<a id="sym-601033"></a>

## UCommonUIInputSettings::GetDefaultVirtualPointerClass

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputSettings.h, строка 128 · function

```
const TSoftClassPtr<UUserWidget> & UCommonUIInputSettings::GetDefaultVirtualPointerClass() const
```

Границы Ctags · строки 128–128

```
128 Возвращает DefaultVirtualPointerClass
```

<a id="sym-601034"></a>

## UCommonUIInputSettings::ShouldLinkCursorToGamepadFocus

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputSettings.h, строка 129 · function

```
bool UCommonUIInputSettings::ShouldLinkCursorToGamepadFocus() const
```

AST · строки 129–129

```
129 Возвращает bLinkCursorToGamepadFocus
```

<a id="sym-601035"></a>

## FBindUIActionArgs::FBindUIActionArgs

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputTypes.h, строка 16 · function

```
FBindUIActionArgs::FBindUIActionArgs(FUIActionTag InActionTag,const FSimpleDelegate & InOnExecuteAction)
```

AST · строки 16–19

```
17 Инициализирует — : ActionTag(InActionTag) , OnExecuteAction(InOnExecuteAction)
19 Пустое тело функции.
```

<a id="sym-601036"></a>

## FBindUIActionArgs::FBindUIActionArgs

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputTypes.h, строка 21 · function

```
FBindUIActionArgs::FBindUIActionArgs(FUIActionTag InActionTag,bool bShouldDisplayInActionBar,const FSimpleDelegate & InOnExecuteAction)
```

AST · строки 21–25

```
22 Инициализирует — : ActionTag(InActionTag) , bDisplayInActionBar(bShouldDisplayInActionBar) , OnExecuteAction(InOnExecuteAction)
25 Пустое тело функции.
```

<a id="sym-601037"></a>

## FBindUIActionArgs::FBindUIActionArgs

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputTypes.h, строка 28 · function

```
FBindUIActionArgs::FBindUIActionArgs(const FDataTableRowHandle & InLegacyActionTableRow,const FSimpleDelegate & InOnExecuteAction)
```

AST · строки 28–31

```
29 Инициализирует — : LegacyActionTableRow(InLegacyActionTableRow) , OnExecuteAction(InOnExecuteAction)
31 Пустое тело функции.
```

<a id="sym-601038"></a>

## FBindUIActionArgs::FBindUIActionArgs

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputTypes.h, строка 34 · function

```
FBindUIActionArgs::FBindUIActionArgs(const FDataTableRowHandle & InLegacyActionTableRow,bool bShouldDisplayInActionBar,const FSimpleDelegate & InOnExecuteAction)
```

AST · строки 34–38

```
35 Инициализирует — : LegacyActionTableRow(InLegacyActionTableRow) , bDisplayInActionBar(bShouldDisplayInActionBar) , OnExecuteAction(InOnExecuteAction)
38 Пустое тело функции.
```

<a id="sym-601039"></a>

## FBindUIActionArgs::FBindUIActionArgs

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputTypes.h, строка 40 · function

```
FBindUIActionArgs::FBindUIActionArgs(const UInputAction * InInputAction,const FSimpleDelegate & InOnExecuteAction)
```

AST · строки 40–43

```
41 Инициализирует — : InputAction(InInputAction) , OnExecuteAction(InOnExecuteAction)
43 Пустое тело функции.
```

<a id="sym-601040"></a>

## FBindUIActionArgs::FBindUIActionArgs

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputTypes.h, строка 45 · function

```
FBindUIActionArgs::FBindUIActionArgs(const UInputAction * InInputAction,bool bShouldDisplayInActionBar,const FSimpleDelegate & InOnExecuteAction)
```

AST · строки 45–49

```
46 Инициализирует — : InputAction(InInputAction) , bDisplayInActionBar(bShouldDisplayInActionBar) , OnExecuteAction(InOnExecuteAction)
49 Пустое тело функции.
```

<a id="sym-601041"></a>

## FBindUIActionArgs::GetActionName

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputTypes.h, строка 51 · prototype

```
UE_API FName FBindUIActionArgs::GetActionName() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599639)

<a id="sym-601042"></a>

## FBindUIActionArgs::ActionHasHoldMappings

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputTypes.h, строка 53 · prototype

```
UE_API bool FBindUIActionArgs::ActionHasHoldMappings() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599640)

<a id="sym-601043"></a>

## FBindUIActionArgs::DECLARE_DELEGATE_OneParam

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputTypes.h, строка 102 · prototype

```
FBindUIActionArgs::DECLARE_DELEGATE_OneParam(FOnHoldActionProgressed,float)
```

Явное объявление · строки 102–102

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnHoldActionProgressed,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-601044"></a>

## FBindUIActionArgs::DECLARE_DELEGATE

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputTypes.h, строка 106 · prototype

```
FBindUIActionArgs::DECLARE_DELEGATE(FOnHoldActionPressed)
```

Явное объявление · строки 106–106

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnHoldActionPressed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-601045"></a>

## FBindUIActionArgs::DECLARE_DELEGATE

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/CommonUIInputTypes.h, строка 110 · prototype

```
FBindUIActionArgs::DECLARE_DELEGATE(FOnHoldActionReleased)
```

Явное объявление · строки 110–110

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnHoldActionReleased). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-601046"></a>

## FUIActionBinding::FUIActionBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 31 · prototype

```
FUIActionBinding::FUIActionBinding()
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-601047"></a>

## FUIActionBinding::FUIActionBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 32 · prototype

```
FUIActionBinding::FUIActionBinding(const FUIActionBinding &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-601048"></a>

## FUIActionBinding::FUIActionBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 33 · prototype

```
FUIActionBinding::FUIActionBinding(FUIActionBinding &&)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-601049"></a>

## FUIActionBinding::TryCreate

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 36 · prototype

```
UE_API FUIActionBindingHandle FUIActionBinding::TryCreate(const UWidget & InBoundWidget,const FBindUIActionArgs & BindArgs)
```

[Разбор связанной реализации](symbols-0600.md#sym-599624)

<a id="sym-601050"></a>

## FUIActionBinding::TryCreate

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 37 · prototype

```
UE_API FUIActionBindingHandle FUIActionBinding::TryCreate(const UWidget & InBoundWidget,const FBindUIActionArgs & BindArgs,int32 UserIndex)
```

[Разбор связанной реализации](symbols-0600.md#sym-599625)

<a id="sym-601051"></a>

## FUIActionBinding::FindBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 39 · prototype

```
UE_API TSharedPtr<FUIActionBinding> FUIActionBinding::FindBinding(FUIActionBindingHandle Handle)
```

[Разбор связанной реализации](symbols-0600.md#sym-599626)

<a id="sym-601052"></a>

## FUIActionBinding::CleanRegistrations

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 40 · prototype

```
UE_API void FUIActionBinding::CleanRegistrations()
```

[Разбор связанной реализации](symbols-0600.md#sym-599627)

<a id="sym-601053"></a>

## FUIActionBinding::operator ==

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 42 · function

```
bool FUIActionBinding::operator ==(const FUIActionBindingHandle & OtherHandle) const
```

Результат определяет оператор == для левого операнда Handle и правого операнда OtherHandle.

AST · строки 42–42

```
42 Возвращает Handle == OtherHandle
```

<a id="sym-601054"></a>

## FUIActionBinding::GetLegacyInputActionData

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 45 · prototype

```
UE_API FCommonInputActionDataBase * FUIActionBinding::GetLegacyInputActionData() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599628)

Комментарий исходника

```
@TODO: Rename non-legacy in 5.3. We no longer have any active plans to remove data tables in CommonUI.
```

<a id="sym-601055"></a>

## FUIActionBinding::ProcessHoldInput

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 47 · prototype

```
UE_API EProcessHoldActionResult FUIActionBinding::ProcessHoldInput(ECommonInputMode ActiveInputMode,FKey Key,EInputEvent InputEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-601056"></a>

## FUIActionBinding::ProcessNormalInput

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 48 · prototype

```
UE_API bool FUIActionBinding::ProcessNormalInput(ECommonInputMode ActiveInputMode,FKey Key,EInputEvent InputEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-601057"></a>

## FUIActionBinding::ToDebugString

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 49 · prototype

```
UE_API FString FUIActionBinding::ToDebugString() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599629)

<a id="sym-601058"></a>

## FUIActionBinding::BeginHold

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 51 · prototype

```
UE_API void FUIActionBinding::BeginHold()
```

[Разбор связанной реализации](symbols-0600.md#sym-599630)

<a id="sym-601059"></a>

## FUIActionBinding::UpdateHold

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 52 · prototype

```
UE_API bool FUIActionBinding::UpdateHold(float TargetHoldTime)
```

[Разбор связанной реализации](symbols-0600.md#sym-599631)

<a id="sym-601060"></a>

## FUIActionBinding::CancelHold

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 53 · prototype

```
UE_API void FUIActionBinding::CancelHold()
```

[Разбор связанной реализации](symbols-0600.md#sym-599633)

<a id="sym-601061"></a>

## FUIActionBinding::BeginRollback

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 54 · prototype

```
UE_API void FUIActionBinding::BeginRollback(float TargetHoldRollbackTime,float HoldTime,FUIActionBindingHandle BindingHandle)
```

[Разбор связанной реализации](symbols-0600.md#sym-599634)

<a id="sym-601062"></a>

## FUIActionBinding::GetSecondsHeld

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 55 · prototype

```
UE_API double FUIActionBinding::GetSecondsHeld() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599632)

<a id="sym-601063"></a>

## FUIActionBinding::IsHoldActive

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 56 · prototype

```
UE_API bool FUIActionBinding::IsHoldActive() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599636)

<a id="sym-601064"></a>

## FUIActionBinding::ResetHold

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 57 · prototype

```
UE_API void FUIActionBinding::ResetHold()
```

[Разбор связанной реализации](symbols-0600.md#sym-599637)

<a id="sym-601065"></a>

## FUIActionBinding::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 82 · prototype

```
FUIActionBinding::DECLARE_MULTICAST_DELEGATE_OneParam(FOnHoldActionProgressedMulticast,float)
```

Явное объявление · строки 82–82

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHoldActionProgressedMulticast,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-601066"></a>

## FUIActionBinding::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 85 · prototype

```
FUIActionBinding::DECLARE_MULTICAST_DELEGATE(FOnHoldActionPressed)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHoldActionPressed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-601067"></a>

## FUIActionBinding::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 88 · prototype

```
FUIActionBinding::DECLARE_MULTICAST_DELEGATE(FOnHoldActionReleased)
```

Явное объявление · строки 88–88

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHoldActionReleased). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-601068"></a>

## FUIActionBinding::FUIActionBinding

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBinding.h, строка 97 · prototype

```
UE_API FUIActionBinding::FUIActionBinding(const UWidget & InBoundWidget,const FBindUIActionArgs & BindArgs)
```

[Разбор связанной реализации](symbols-0600.md#sym-599621)

<a id="sym-601069"></a>

## FUIActionBindingHandle::IsValid

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 24 · prototype

```
UE_API bool FUIActionBindingHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599641)

<a id="sym-601070"></a>

## FUIActionBindingHandle::Unregister

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 25 · prototype

```
UE_API void FUIActionBindingHandle::Unregister()
```

[Разбор связанной реализации](symbols-0600.md#sym-599642)

<a id="sym-601071"></a>

## FUIActionBindingHandle::ResetHold

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 28 · prototype

```
UE_API void FUIActionBindingHandle::ResetHold()
```

[Разбор связанной реализации](symbols-0600.md#sym-599643)

Комментарий исходника

```
Calls ResetHold() on the Action Binding, which in turn resets the hold progress to 0.0
```

<a id="sym-601072"></a>

## FUIActionBindingHandle::GetActionName

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 30 · prototype

```
UE_API FName FUIActionBindingHandle::GetActionName() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599644)

<a id="sym-601073"></a>

## FUIActionBindingHandle::GetDisplayName

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 32 · prototype

```
UE_API FText FUIActionBindingHandle::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599645)

<a id="sym-601074"></a>

## FUIActionBindingHandle::SetDisplayName

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 35 · prototype

```
UE_API void FUIActionBindingHandle::SetDisplayName(const FText & DisplayName)
```

[Разбор связанной реализации](symbols-0600.md#sym-599646)

Комментарий исходника

```
Should not be called often as broadcasts UCommonUIActionRouterBase::OnBoundActionsUpdated event
```

<a id="sym-601075"></a>

## FUIActionBindingHandle::GetDisplayInActionBar

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 37 · prototype

```
UE_API bool FUIActionBindingHandle::GetDisplayInActionBar() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599647)

<a id="sym-601076"></a>

## FUIActionBindingHandle::SetDisplayInActionBar

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 40 · prototype

```
UE_API void FUIActionBindingHandle::SetDisplayInActionBar(const bool bDisplayInActionBar)
```

[Разбор связанной реализации](symbols-0600.md#sym-599648)

Комментарий исходника

```
Should not be called often as broadcasts UCommonUIActionRouterBase::OnBoundActionsUpdated event
```

<a id="sym-601077"></a>

## FUIActionBindingHandle::GetBoundWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 42 · prototype

```
UE_API const UWidget * FUIActionBindingHandle::GetBoundWidget() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599649)

<a id="sym-601078"></a>

## FUIActionBindingHandle::GetBoundLocalPlayer

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 44 · prototype

```
UE_API ULocalPlayer * FUIActionBindingHandle::GetBoundLocalPlayer() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599650)

<a id="sym-601079"></a>

## FUIActionBindingHandle::FUIActionBindingHandle

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 46 · function

```
FUIActionBindingHandle::FUIActionBindingHandle()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-601080"></a>

## FUIActionBindingHandle::operator ==

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 47 · function

```
bool FUIActionBindingHandle::operator ==(const FUIActionBindingHandle & Other) const
```

Результат определяет оператор == для левого операнда RegistrationId и правого операнда Other.RegistrationId.

AST · строки 47–47

```
47 Возвращает RegistrationId == Other.RegistrationId
```

<a id="sym-601081"></a>

## FUIActionBindingHandle::operator !=

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 48 · function

```
bool FUIActionBindingHandle::operator !=(const FUIActionBindingHandle & Other) const
```

AST · строки 48–48

```
48 Возвращает !operator==(Other)
```

<a id="sym-601082"></a>

## GetTypeHash

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 50 · function

```
uint32 GetTypeHash(const FUIActionBindingHandle & Handle)
```

AST · строки 50–53

```
52 Возвращает ::GetTypeHash(Handle.RegistrationId)
```

<a id="sym-601083"></a>

## FUIActionBindingHandle::FUIActionBindingHandle

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 63 · function

```
FUIActionBindingHandle::FUIActionBindingHandle(int32 InRegistrationId)
```

AST · строки 63–65

```
64 Инициализирует — : RegistrationId(InRegistrationId)
65 Пустое тело функции.
```

<a id="sym-601084"></a>

## FActivationMetadata::FActivationMetadata

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 80 · function

```
FActivationMetadata::FActivationMetadata()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-601085"></a>

## FActivationMetadata::FActivationMetadata

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 81 · function

```
FActivationMetadata::FActivationMetadata(uint8 InMetadataEnum)
```

AST · строки 81–81

```
81 Инициализирует — : MetadataEnum(InMetadataEnum)
81 Пустое тело функции.
```

<a id="sym-601086"></a>

## FActivationMetadata::GetMetadataEnum

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 83 · function

```
TOptional<uint8> FActivationMetadata::GetMetadataEnum() const
```

AST · строки 83–83

```
83 Возвращает MetadataEnum
```

<a id="sym-601087"></a>

## FUIInputConfig::GetInputMode

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 98 · function

```
ECommonInputMode FUIInputConfig::GetInputMode() const
```

AST · строки 98–98

```
98 Возвращает InputMode
```

<a id="sym-601088"></a>

## FUIInputConfig::GetMouseCaptureMode

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 99 · function

```
EMouseCaptureMode FUIInputConfig::GetMouseCaptureMode() const
```

AST · строки 99–99

```
99 Возвращает MouseCaptureMode
```

<a id="sym-601089"></a>

## FUIInputConfig::GetMouseLockMode

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 100 · function

```
EMouseLockMode FUIInputConfig::GetMouseLockMode() const
```

AST · строки 100–100

```
100 Возвращает MouseLockMode
```

<a id="sym-601090"></a>

## FUIInputConfig::HideCursorDuringViewportCapture

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 101 · function

```
bool FUIInputConfig::HideCursorDuringViewportCapture() const
```

AST · строки 101–101

```
101 Возвращает bHideCursorDuringViewportCapture
```

<a id="sym-601091"></a>

## FUIInputConfig::FUIInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 103 · prototype

```
UE_API FUIInputConfig::FUIInputConfig()
```

[Разбор связанной реализации](symbols-0600.md#sym-599651)

<a id="sym-601092"></a>

## FUIInputConfig::FUIInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 104 · prototype

```
UE_API FUIInputConfig::FUIInputConfig(ECommonInputMode InInputMode,EMouseCaptureMode InMouseCaptureMode,bool bInHideCursorDuringViewportCapture=true)
```

[Разбор связанной реализации](symbols-0600.md#sym-599652)

<a id="sym-601093"></a>

## FUIInputConfig::FUIInputConfig

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 105 · prototype

```
UE_API FUIInputConfig::FUIInputConfig(ECommonInputMode InInputMode,EMouseCaptureMode InMouseCaptureMode,EMouseLockMode InMouseLockMode,bool bInHideCursorDuringViewportCapture=true)
```

[Разбор связанной реализации](symbols-0600.md#sym-599653)

<a id="sym-601094"></a>

## FUIInputConfig::operator ==

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 107 · function

```
bool FUIInputConfig::operator ==(const FUIInputConfig & Other) const
```

AST · строки 107–115

```
109 Возвращает bIgnoreMoveInput == Other.bIgnoreMoveInput && bIgnoreLookInput == Other.bIgnoreLookInput && InputMode == Other.InputMode && MouseCaptureMode == Other.MouseCaptureMode && MouseLockMode == Other.MouseLockMode && bHideCursorDuringViewportCapture == Other.bHideCursorDuringViewportCapture
```

<a id="sym-601095"></a>

## FUIInputConfig::operator !=

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 117 · function

```
bool FUIInputConfig::operator !=(const FUIInputConfig & Other) const
```

AST · строки 117–120

```
119 Возвращает !operator==(Other)
```

<a id="sym-601096"></a>

## FUIInputConfig::ToString

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Input/UIActionBindingHandle.h, строка 129 · prototype

```
UE_API FString FUIInputConfig::ToString() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599654)

Комментарий исходника

```
Simplification of config as string
```

<a id="sym-601097"></a>

## SAnalogSlider::SLATE_BEGIN_ARGS

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SAnalogSlider.h, строка 18 · function

```
SAnalogSlider::SLATE_BEGIN_ARGS(SAnalogSlider)
```

AST · строки 18–32

```
19 Инициализирует — : _IndentHandle(true) , _Locked(false) , _Orientation(EOrientation::Orient_Horizontal) , _SliderBarColor(FLinearColor::White) , _SliderHandleColor(FLinearColor::White) , _Style(&FCoreStyle::Get().GetWidgetStyle<FSliderStyle>("Slider")) , _StepSize(0.01f) , _Value(1.f) , _IsFocusable(true) , _OnMouseCaptureBegin() , _OnMouseCaptureEnd() , _OnValueChanged() , _OnAnalogCapture()
32 Пустое тело функции.
```

<a id="sym-601098"></a>

## SAnalogSlider::SLATE_ATTRIBUTE

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SAnalogSlider.h, строка 35 · prototype

```
SAnalogSlider::SLATE_ATTRIBUTE(bool,IndentHandle)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Whether the slidable area should be indented to fit the handle.
```

<a id="sym-601099"></a>

## SAnalogSlider::OnMouseButtonDown

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SAnalogSlider.h, строка 89 · prototype

```
UE_API FReply SAnalogSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0600.md#sym-599794)

Комментарий исходника

```
Input overrides, for adding controller input to the slider
```

<a id="sym-601100"></a>

## SAnalogSlider::OnMouseButtonUp

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SAnalogSlider.h, строка 90 · prototype

```
UE_API FReply SAnalogSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0600.md#sym-599795)

<a id="sym-601101"></a>

## SAnalogSlider::OnAnalogValueChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SAnalogSlider.h, строка 91 · prototype

```
UE_API FReply SAnalogSlider::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-0600.md#sym-599796)

<a id="sym-601102"></a>

## SAnalogSlider::OnNavigation

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SAnalogSlider.h, строка 92 · prototype

```
UE_API FNavigationReply SAnalogSlider::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

[Разбор связанной реализации](symbols-0600.md#sym-599797)

<a id="sym-601103"></a>

## SAnalogSlider::SetUsingGamepad

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SAnalogSlider.h, строка 94 · prototype

```
UE_API void SAnalogSlider::SetUsingGamepad(bool InUsingGamepad)
```

[Разбор связанной реализации](symbols-0600.md#sym-599798)

<a id="sym-601104"></a>

## SCommonButtonTableRow::SLATE_BEGIN_ARGS

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonButtonTableRow.h, строка 18 · function

```
SCommonButtonTableRow::SLATE_BEGIN_ARGS(SCommonButtonTableRow<ItemType>)
```

AST · строки 18–21

```
19 Инициализирует — :_bAllowDragging(true), _bAllowKeepPreselectedItems(true)
21 Пустое тело функции.
```

<a id="sym-601105"></a>

## SCommonButtonTableRow::Construct

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonButtonTableRow.h, строка 39 · function

```
void SCommonButtonTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,UUserWidget & InChildWidget,UListViewBase * InOwnerListView)
```

AST с фрагментами · строки 39–70

```
41 Фрагмент с неоднозначным синтаксисом — SObjectTableRow<ItemType>::Construct( typename SObjectTableRow<ItemType>::FArguments() .bAllowDragging(InArgs._bAllowDragging) .bAllowDragDrop(InArgs._bAllowDragDrop) .bAllowKeepPreselectedItems(InArgs._bAllowKeepPreselectedItems) .OnHovered(InArgs._OnHovered) .OnUnhovered(InArgs._OnUnhovered) .OnRowCanAcceptDrop(InArgs._OnRowCanAcceptDrop) .OnRowAcceptDrop(InArgs._OnRowAcceptDrop) .OnRowDragDetected(InArgs._OnRowDragDetected) .OnRowDragLeave(InArgs._OnRowDragLeave) .OnRowDragEnter(InArgs._OnRowDragEnter) .OnRowDragCancelled(InArgs._OnRowDragCancelled) [ InArgs._Content.Widget ], InOwnerTableView, InChildWidget, InOwnerListView); UCommonButtonBase* CommonButton = Cast<UCommonButtonBase>(&InChildWidget); if (ensureMsgf(CommonButton, TEXT("The widget object attached to an SCommonButtonTableRow is always expected to be a UCommonButtonBase.")))
63 Объявляет — ESelectionMode::Type SelectionMode = this->GetSelectionMode();
64 Вызывает CommonButton->SetIsToggleable(SelectionMode == ESelectionMode::SingleToggle || SelectionMode == ESelectionMode::Multi)
65 Вызывает CommonButton->SetIsSelectable(SelectionMode != ESelectionMode::None)
66 Вызывает CommonButton->SetIsInteractableWhenSelected(SelectionMode != ESelectionMode::None)
67 Вызывает CommonButton->SetAllowDragDrop(InArgs._bAllowDragDrop)
68 Вызывает CommonButton->SetTouchMethod(EButtonTouchMethod::PreciseTap)
```

<a id="sym-601106"></a>

## SCommonButtonTableRow::OnMouseEnter

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonButtonTableRow.h, строка 73 · function

```
void SCommonButtonTableRow::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Передаёт управление SObjectWidget::OnMouseEnter с аргументами MyGeometry, MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает SObjectWidget::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-601107"></a>

## SCommonButtonTableRow::OnMouseLeave

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonButtonTableRow.h, строка 74 · function

```
void SCommonButtonTableRow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Передаёт управление SObjectWidget::OnMouseLeave с аргументами MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 74–74

```
74 Вызывает SObjectWidget::OnMouseLeave(MouseEvent)
```

<a id="sym-601108"></a>

## SCommonButtonTableRow::OnMouseButtonDown

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonButtonTableRow.h, строка 75 · function

```
FReply SCommonButtonTableRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат SObjectWidget::OnMouseButtonDown с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает SObjectWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-601109"></a>

## SCommonButtonTableRow::OnMouseButtonUp

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonButtonTableRow.h, строка 76 · function

```
FReply SCommonButtonTableRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат SObjectWidget::OnMouseButtonUp с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает SObjectWidget::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-601110"></a>

## SCommonButtonTableRow::OnMouseButtonDoubleClick

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonButtonTableRow.h, строка 77 · function

```
FReply SCommonButtonTableRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает FReply::Handled()
```

<a id="sym-601111"></a>

## SCommonButtonTableRow::InitializeObjectRow

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonButtonTableRow.h, строка 80 · function

```
void SCommonButtonTableRow::InitializeObjectRow()
```

AST · строки 80–115

```
82 Вызывает SObjectTableRow<ItemType>::InitializeObjectRow()
84 Если (UCommonButtonBase* CommonButton = Cast<UCommonButtonBase>(this->WidgetObject))
86   Вызывает CommonButton->OnClicked().AddSP(this, &SCommonButtonTableRow::HandleButtonClicked)
87   Вызывает CommonButton->OnDoubleClicked().AddSP(this, &SCommonButtonTableRow::HandleButtonDoubleClicked)
88   Вызывает CommonButton->OnHovered().AddSP(this, &SCommonButtonTableRow::HandleButtonHovered)
89   Вызывает CommonButton->OnUnhovered().AddSP(this, &SCommonButtonTableRow::HandleButtonUnhovered)
90   Вызывает CommonButton->OnIsSelectedChanged().AddSP(this, &SCommonButtonTableRow::HandleButtonSelectionChanged)
92   Если (this->GetAllowDragDrop())
94     Вызывает CommonButton->OnCommonButtonDragDetected().BindSP(this, &SCommonButtonTableRow::OnDragDetected)
95     Вызывает CommonButton->OnCommonButtonDragEnter().BindSP(this, &SCommonButtonTableRow::OnDragEnter)
96     Вызывает CommonButton->OnCommonButtonDragLeave().BindSP(this, &SCommonButtonTableRow::OnDragLeave)
97     Вызывает CommonButton->OnCommonButtonDragOver().BindSP(this, &SCommonButtonTableRow::OnDragOver)
98     Вызывает CommonButton->OnCommonButtonDrop().BindSP(this, &SCommonButtonTableRow::OnDrop)
101   Если (this->IsItemSelectable())
103     Объявляет — const bool bIsItemSelected = this->IsItemSelected();
104     Если (bIsItemSelected != CommonButton->GetSelected())
107       Вызывает CommonButton->SetSelectedInternal(bIsItemSelected, false, false)
110   Иначе
112     Вызывает CommonButton->SetIsSelectable(false)
```

<a id="sym-601112"></a>

## SCommonButtonTableRow::ResetObjectRow

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonButtonTableRow.h, строка 117 · function

```
void SCommonButtonTableRow::ResetObjectRow()
```

AST · строки 117–141

```
119 Вызывает SObjectTableRow<ItemType>::ResetObjectRow()
121 Если (UCommonButtonBase* CommonButton = Cast<UCommonButtonBase>(this->WidgetObject))
123   Вызывает CommonButton->OnClicked().RemoveAll(this)
124   Вызывает CommonButton->OnDoubleClicked().RemoveAll(this)
125   Вызывает CommonButton->OnHovered().RemoveAll(this)
126   Вызывает CommonButton->OnUnhovered().RemoveAll(this)
127   Вызывает CommonButton->OnIsSelectedChanged().RemoveAll(this)
129   Вызывает CommonButton->OnCommonButtonDragDetected().Unbind()
130   Вызывает CommonButton->OnCommonButtonDragEnter().Unbind()
131   Вызывает CommonButton->OnCommonButtonDragLeave().Unbind()
132   Вызывает CommonButton->OnCommonButtonDragOver().Unbind()
133   Вызывает CommonButton->OnCommonButtonDrop().Unbind()
135   Если (CommonButton->GetSelected())
138     Вызывает CommonButton->SetSelectedInternal(false, false, false)
```

<a id="sym-601113"></a>

## SCommonButtonTableRow::DetectItemSelectionChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonButtonTableRow.h, строка 143 · function

```
void SCommonButtonTableRow::DetectItemSelectionChanged()
```

AST · строки 143–159

```
145 Вызывает SObjectTableRow<ItemType>::DetectItemSelectionChanged()
147 Объявляет — TSharedRef<ITypedTableView<ItemType>> OwnerTable = this->OwnerTablePtr.Pin().ToSharedRef();
148 Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = this->GetItemForThis(OwnerTable))
152   Объявляет — const UCommonButtonBase* CommonButton = Cast<UCommonButtonBase>(this->WidgetObject);
153   Объявляет — const bool bIsItemSelected = OwnerTable->Private_IsItemSelected(*MyItemPtr);
154   Если (CommonButton && CommonButton->GetSelected() != bIsItemSelected)
156     Вызывает OnItemSelectionChanged(bIsItemSelected)
```

<a id="sym-601114"></a>

## SCommonButtonTableRow::OnItemSelectionChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonButtonTableRow.h, строка 161 · function

```
void SCommonButtonTableRow::OnItemSelectionChanged(bool bIsItemSelected)
```

AST · строки 161–172

```
163 Вызывает SObjectTableRow<ItemType>::OnItemSelectionChanged(bIsItemSelected)
167 Объявляет — UCommonButtonBase* CommonButton = Cast<UCommonButtonBase>(this->WidgetObject);
168 Если (CommonButton && CommonButton->GetSelected() != bIsItemSelected)
170   Вызывает CommonButton->SetSelectedInternal(bIsItemSelected, false)
```

<a id="sym-601115"></a>

## SCommonButtonTableRow::HandleButtonClicked

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonButtonTableRow.h, строка 175 · function

```
void SCommonButtonTableRow::HandleButtonClicked()
```

AST · строки 175–183

```
177 Объявляет — TSharedRef<ITypedTableView<ItemType>> OwnerTable = this->OwnerTablePtr.Pin().ToSharedRef();
179 Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = this->GetItemForThis(OwnerTable))
181   Вызывает OwnerTable->Private_OnItemClicked(*MyItemPtr)
```

<a id="sym-601116"></a>

## SCommonButtonTableRow::HandleButtonDoubleClicked

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonButtonTableRow.h, строка 185 · function

```
void SCommonButtonTableRow::HandleButtonDoubleClicked()
```

AST · строки 185–196

```
187 Объявляет — TSharedRef<ITypedTableView<ItemType>> OwnerTable = this->OwnerTablePtr.Pin().ToSharedRef();
189 Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = this->GetItemForThis(OwnerTable))
191   Вызывает OwnerTable->Private_OnItemDoubleClicked(*MyItemPtr)
```

<a id="sym-601117"></a>

## SCommonButtonTableRow::HandleButtonHovered

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonButtonTableRow.h, строка 198 · function

```
void SCommonButtonTableRow::HandleButtonHovered()
```

Передаёт управление this->OnHovered.ExecuteIfBound с аргументами *this->WidgetObject. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает this->OnHovered.ExecuteIfBound(*this->WidgetObject)
```

<a id="sym-601118"></a>

## SCommonButtonTableRow::HandleButtonUnhovered

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonButtonTableRow.h, строка 203 · function

```
void SCommonButtonTableRow::HandleButtonUnhovered()
```

Передаёт управление this->OnUnhovered.ExecuteIfBound с аргументами *this->WidgetObject. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает this->OnUnhovered.ExecuteIfBound(*this->WidgetObject)
```

<a id="sym-601119"></a>

## SCommonButtonTableRow::HandleButtonSelectionChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonButtonTableRow.h, строка 208 · function

```
void SCommonButtonTableRow::HandleButtonSelectionChanged(bool bIsButtonSelected)
```

AST · строки 208–233

```
210 Объявляет — const ESelectionMode::Type SelectionMode = this->GetSelectionMode();
211 Если (ensure(SelectionMode != ESelectionMode::None) && bIsButtonSelected != this->IsItemSelected())
213   Объявляет — TSharedRef<ITypedTableView<ItemType>> OwnerTable = this->OwnerTablePtr.Pin().ToSharedRef();
215   Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = this->GetItemForThis(OwnerTable))
217     Если (bIsButtonSelected)
219       Если (SelectionMode != ESelectionMode::Multi)
221         Вызывает OwnerTable->Private_ClearSelection()
223       Вызывает OwnerTable->Private_SetItemSelection(*MyItemPtr, true, true)
225     Иначе
227       Вызывает OwnerTable->Private_SetItemSelection(*MyItemPtr, false, true)
230     Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::Direct)
```

<a id="sym-601120"></a>

## SCommonHierarchicalScrollBox::OnNavigation

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonHierarchicalScrollBox.h, строка 16 · prototype

```
FNavigationReply SCommonHierarchicalScrollBox::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

[Разбор связанной реализации](symbols-0600.md#sym-599800)

Комментарий исходника

```
SWidget interface
This is a near copy of SScrollBox::OnNavigation. Ideally AppendFocusableChildren would be a virtual function in SScrollbox, but I
don't have enough time to test functional changes to a core slate widget at the time of this writing. It was safer to isolate it.
to this widget where I can test every case where it is used.
```

<a id="sym-601121"></a>

## SCommonHierarchicalScrollBox::AppendFocusableChildren

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonHierarchicalScrollBox.h, строка 20 · prototype

```
void SCommonHierarchicalScrollBox::AppendFocusableChildren(TArray<TSharedRef<SWidget>> & OutChildren,TSharedRef<SWidget> Owner)
```

[Разбор связанной реализации](symbols-0600.md#sym-599799)

<a id="sym-601122"></a>

## SCommonTileView::OnFocusReceived

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonTileView.h, строка 15 · function

```
FReply SCommonTileView::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 15–94

```
17 Если (bScrollToSelectedOnFocus && (InFocusEvent.GetCause() == EFocusCause::Navigation || InFocusEvent.GetCause() == EFocusCause::SetDirectly))
19   Если (this->HasValidItemsSource() && this->GetItems().Num() > 0)
21     Объявляет — typename TListTypeTraits<ItemType>::NullableType ItemNavigatedTo = TListTypeTraits<ItemType>::MakeNullPtr();
23     Если (this->bEnableProximateEntryNavigation)
27       Вызывает this->TryResolveProximateFocusEntry(ItemNavigatedTo, InFocusEvent)
29     Иначе
34       Если (this->GetNumItemsSelected() == 0)
36         Объявляет — ItemType FirstItem = this->GetItems()[0];
37         Вызывает this->SetSelection(FirstItem, ESelectInfo::OnNavigation)
38         Вызывает this->RequestNavigateToItem(FirstItem, InFocusEvent.GetUser())
40       Иначе
42         Объявляет — TArray<ItemType> ItemArray;
43         Вызывает this->GetSelectedItems(ItemArray)
45         Объявляет — ItemType FirstSelected = ItemArray[0];
46         Вызывает this->SetSelection(FirstSelected, ESelectInfo::OnNavigation)
47         Вызывает this->RequestNavigateToItem(FirstSelected, InFocusEvent.GetUser())
51     Если (TListTypeTraits<ItemType>::IsPtrValid(ItemNavigatedTo))
53       Объявляет — ItemType SelectedItem = TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType(ItemNavigatedTo);
55       Объявляет — TOptional<ItemType> FirstValidItem = this->Private_FindNextSelectableOrNavigable(SelectedItem);
56       Если (FirstValidItem.IsSet())
58         Если (this->bSelectItemOnNavigation)
60           Вызывает this->SetSelection(FirstValidItem.GetValue(), ESelectInfo::OnNavigation)
62         Иначе
64           Записывает в this->SelectorItem значение FirstValidItem.GetValue()
70         Объявляет — bool bFocusedImmediately = false;
71         Если (InFocusEvent.GetCause() == EFocusCause::SetDirectly)
73           Если (TSharedPtr<ITableRow> Row = this->WidgetFromItem(FirstValidItem.GetValue()))
75             Объявляет — const FSlateRect ListRect = this->GetCachedGeometry().GetRenderBoundingRect();
76             Объявляет — const FSlateRect ItemRect = Row->AsWidget()->GetCachedGeometry().GetRenderBoundingRect();
77             Если (ListRect.ContainsRect(ItemRect))
79               Вызывает FSlateApplication::Get().SetUserFocus(InFocusEvent.GetUser(), Row->AsWidget(), EFocusCause::SetDirectly)
80               Записывает в bFocusedImmediately значение true
84         Если (!bFocusedImmediately)
86           Вызывает this->RequestNavigateToItem(FirstValidItem.GetValue(), InFocusEvent.GetUser())
92 Записывает в bScrollToSelectedOnFocus значение true
93 Возвращает STileView<ItemType>::OnFocusReceived(MyGeometry, InFocusEvent)
```

<a id="sym-601123"></a>

## SCommonTileView::OnFocusChanging

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonTileView.h, строка 96 · function

```
void SCommonTileView::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 96–189

```
98 Вызывает STileView<ItemType>::OnFocusChanging(PreviousFocusPath, NewWidgetPath, InFocusEvent)
100 Если (!NewWidgetPath.IsValid())
102   Завершает вызов без значения
105 Объявляет — const TSharedPtr<SWidget> NewWidget = NewWidgetPath.GetLastWidget();
106 Если (this->bEnableProximateEntryNavigation && NewWidget.IsValid() && NewWidget.Get() != this && NewWidgetPath.ContainsWidget(this))
108   Если (!PreviousFocusPath.ContainsWidget(this) || !TListTypeTraits<ItemType>::IsPtrValid(this->SelectorItem))
110     Вызывает this->SyncSelectorItemFromFocusPath(NewWidgetPath, InFocusEvent.GetUser())
116   Объявляет — TSharedPtr<SWidget> RowWidget;
117   Объявляет — TSharedPtr<ITableRow> SelectorRow;
118   Если (TListTypeTraits<ItemType>::IsPtrValid(this->SelectorItem))
120     Объявляет — const ItemType CurrentItem = TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType(this->SelectorItem);
121     Записывает в SelectorRow значение this->WidgetFromItem(CurrentItem)
122     Если (SelectorRow.IsValid())
124       Записывает в RowWidget значение SelectorRow->AsWidget()
128   Если (RowWidget.IsValid() && NewWidget == RowWidget)
131     Объявляет — const UUserWidget* EntryWidget = SelectorRow->GetUserWidget();
132     Если (EntryWidget && !EntryWidget->IsA<UCommonButtonBase>())
134       Если (const UWidget* DesiredFocus = EntryWidget->GetDesiredFocusWidget())
136         Записывает в IntraEntrySourceWidget значение DesiredFocus->GetCachedWidget()
140   Иначе
143     Записывает в IntraEntrySourceWidget значение NewWidget
146   Объявляет — bool bIsOutermostList = true;
147   Цикл — for (int32 i = 0; i < NewWidgetPath.Widgets.Num(); ++i)
149     Если (&NewWidgetPath.Widgets[i].Widget.Get() == this)
149       Выходит из ближайшего цикла или switch — break;
150     Если (NewWidgetPath.Widgets[i].Widget->IsTableView())
152       Записывает в bIsOutermostList значение false
153       Выходит из ближайшего цикла или switch — break;
156   Если (bIsOutermostList)
158     Вызывает this->ScrollNestedClippedWidgetIntoView(*NewWidget)
161 Иначе
161   Если (this->bEnableProximateEntryNavigation && NewWidget.IsValid() && NewWidget.Get() == this && InFocusEvent.GetCause() == EFocusCause::Navigation && !PreviousFocusPath.ContainsWidget(this))
165     Если (!FSlateApplication::Get().GetPendingNavigationContext<UE::Slate::Private::FListViewNavigationContext>(InFocusEvent.GetUser()).IsValid())
167       Если (const TSharedPtr<SWidget> PreviousWidget = PreviousFocusPath.GetLastWidget().Pin())
169         Объявляет — const FSlateRect SourceRect = PreviousWidget->GetCachedGeometry().GetRenderBoundingRect();
170         Объявляет — const FSlateRect ListRect = this->GetCachedGeometry().GetRenderBoundingRect();
172         Объявляет — EUINavigation InferredType = EUINavigation::Invalid;
173         Если (SourceRect.Bottom <= ListRect.Top)
173           Записывает в InferredType значение EUINavigation::Down
174         Иначе
174           Если (SourceRect.Top >= ListRect.Bottom)
174             Записывает в InferredType значение EUINavigation::Up
175           Иначе
175             Если (SourceRect.Right <= ListRect.Left)
175               Записывает в InferredType значение EUINavigation::Right
176             Иначе
176               Если (SourceRect.Left >= ListRect.Right)
176                 Записывает в InferredType значение EUINavigation::Left
178         Если (InferredType != EUINavigation::Invalid)
180           Объявляет — TSharedRef<UE::Slate::Private::FListViewNavigationContext> NavContext = MakeShared<UE::Slate::Private::FListViewNavigationContext>();
182           Записывает в NavContext->SourceWidget значение PreviousWidget
183           Записывает в NavContext->NavigationType значение InferredType
184           Вызывает FSlateApplication::Get().SetPendingNavigationContext(InFocusEvent.GetUser(), NavContext)
```

<a id="sym-601124"></a>

## SCommonTileView::OnNavigation

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonTileView.h, строка 191 · function

```
FNavigationReply SCommonTileView::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

AST · строки 191–395

```
193 Если (!this->bEnableProximateEntryNavigation)
195   Возвращает STileView<ItemType>::OnNavigation(MyGeometry, InNavigationEvent)
200 Объявляет — TSharedPtr<SWidget> SourceWidget = IntraEntrySourceWidget.Pin();
201 Если (!SourceWidget.IsValid())
203   Если (const TSharedPtr<FSlateUser> User = FSlateApplication::Get().GetUser(InNavigationEvent.GetUserIndex()))
205     Записывает в SourceWidget значение User->GetFocusedWidget()
210 Если (SourceWidget.IsValid() && TListTypeTraits<ItemType>::IsPtrValid(this->SelectorItem))
212   Объявляет — const ItemType CurrentItem = TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType(this->SelectorItem);
213   Если (const TSharedPtr<ITableRow> CurrentRow = this->WidgetFromItem(CurrentItem))
215     Объявляет — const TSharedRef<SWidget> RowWidget = CurrentRow->AsWidget();
216     Объявляет — const UUserWidget* EntryWidget = CurrentRow->GetUserWidget();
218     Если (EntryWidget && !EntryWidget->IsA<UCommonButtonBase>())
220       Если (const TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(SourceWidget.ToSharedRef()))
222         Объявляет — const FArrangedWidget SourceArranged(SourceWidget.ToSharedRef(), SourceWidget->GetCachedGeometry());
223         Объявляет — const FArrangedWidget BoundaryArranged(RowWidget, RowWidget->GetCachedGeometry());
225         Если (const TSharedPtr<SWidget> IntraEntryTarget = Window->GetHittestGrid().FindNextFocusableWidget( SourceArranged, InNavigationEvent.GetNavigationType(), FNavigationReply::Stop(), BoundaryArranged, InNavigationEvent.GetUserIndex()))
232           Объявляет — const FSlateRect ListRect = this->GetCachedGeometry().GetRenderBoundingRect();
233           Объявляет — const FSlateRect ChildRect = IntraEntryTarget->GetCachedGeometry().GetRenderBoundingRect();
234           Объявляет — const bool bFullyVisible = ChildRect.Top >= ListRect.Top && ChildRect.Bottom <= ListRect.Bottom && ChildRect.Left >= ListRect.Left && ChildRect.Right <= ListRect.Right;
236           Если (bFullyVisible)
239             Вызывает IntraEntrySourceWidget.Reset()
240             Вызывает FSlateApplication::Get().SetUserFocus( InNavigationEvent.GetUserIndex(), IntraEntryTarget.ToSharedRef(), EFocusCause::Navigation)
244             Возвращает FNavigationReply::Explicit(nullptr)
254 Если (!this->bIsGamepadScrollingEnabled && this->HasValidItemsSource() && TListTypeTraits<ItemType>::IsPtrValid(this->SelectorItem))
258   Объявляет — const TArrayView<const ItemType> Items = this->GetItems();
259   Объявляет — const int32 NumItems = Items.Num();
260   Объявляет — const int32 NumItemsPerLine = this->GetNumItemsPerLine();
261   Если (NumItems > 0 && NumItemsPerLine > 0)
263     Объявляет — const int32 CurSelectionIndex = Items.Find( TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType(this->SelectorItem));
266     Объявляет — const EUINavigation NavType = InNavigationEvent.GetNavigationType();
267     Объявляет — const bool bNavForward = (this->Orientation == Orient_Vertical && NavType == EUINavigation::Down) || (this->Orientation == Orient_Horizontal && NavType == EUINavigation::Right);
270     Если (bNavForward)
272       Объявляет — int32 AttemptSelectIndex = CurSelectionIndex + NumItemsPerLine;
273       Если (!Items.IsValidIndex(AttemptSelectIndex))
275         Объявляет — const int32 NumLines = FMath::CeilToInt(static_cast<float>(NumItems) / static_cast<float>(NumItemsPerLine));
276         Объявляет — const int32 CurLine = FMath::CeilToInt(static_cast<float>(CurSelectionIndex + 1) / static_cast<float>(NumItemsPerLine));
278         Объявляет — const int32 GeneratedItems = static_cast<int32>(this->GetNumLiveWidgets());
279         Объявляет — const int32 GeneratedLines = FMath::CeilToInt(static_cast<float>(GeneratedItems) / static_cast<float>(NumItemsPerLine));
280         Объявляет — const int32 EffectiveLines = FMath::Min(NumLines, GeneratedLines);
281         Если (CurLine < EffectiveLines)
283           Записывает в AttemptSelectIndex значение NumItems - 1
284           Объявляет — TOptional<ItemType> ItemToSelect = this->Private_FindNextSelectableOrNavigableWithIndexAndDirection( Items[AttemptSelectIndex], AttemptSelectIndex, AttemptSelectIndex >= CurSelectionIndex);
286           Если (ItemToSelect.IsSet())
288             Вызывает this->NavigationSelect(ItemToSelect.GetValue(), InNavigationEvent)
289             Возвращает FNavigationReply::Explicit(nullptr)
298 Объявляет — const FNavigationReply Reply = STileView<ItemType>::OnNavigation(MyGeometry, InNavigationEvent);
302 Если (const TSharedPtr<UE::Slate::Private::FListViewNavigationContext> NavContext = FSlateApplication::Get().GetPendingNavigationContext<UE::Slate::Private::FListViewNavigationContext>(InNavigationEvent.GetUserIndex()))
305   Если (const TSharedPtr<SWidget> PreciseSource = IntraEntrySourceWidget.Pin())
307     Записывает в NavContext->SourceWidget значение PreciseSource
310 Вызывает IntraEntrySourceWidget.Reset()
313 Если (Reply.GetBoundaryRule() == EUINavigationRule::Explicit && SourceWidget.IsValid() && TListTypeTraits<ItemType>::IsPtrValid(this->SelectorItem))
316   Вызывает this->PendingScrollContextWidget.Reset()
317   Записывает в this->PendingProximateNavType значение EUINavigation::Invalid
319   Объявляет — const ItemType NewItem = TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType(this->SelectorItem);
320   Если (const TSharedPtr<ITableRow> NewRow = this->WidgetFromItem(NewItem))
322     Объявляет — const TSharedRef<SWidget> RowWidget = NewRow->AsWidget();
323     Объявляет — const UUserWidget* EntryWidget = NewRow->GetUserWidget();
325     Если (EntryWidget && !EntryWidget->IsA<UCommonButtonBase>())
327       Если (const TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(SourceWidget.ToSharedRef()))
329         Объявляет — const FArrangedWidget SourceArranged(SourceWidget.ToSharedRef(), SourceWidget->GetCachedGeometry());
330         Объявляет — const FArrangedWidget BoundaryArranged(RowWidget, RowWidget->GetCachedGeometry());
332         Если (const TSharedPtr<SWidget> ProximateChild = Window->GetHittestGrid().FindNextFocusableWidget( SourceArranged, InNavigationEvent.GetNavigationType(), FNavigationReply::Stop(), BoundaryArranged, InNavigationEvent.GetUserIndex()))
339           Объявляет — const FSlateRect ListRect = this->GetCachedGeometry().GetRenderBoundingRect();
340           Объявляет — const FSlateRect ChildRect = ProximateChild->GetCachedGeometry().GetRenderBoundingRect();
341           Объявляет — const bool bFullyVisible = ChildRect.Top >= ListRect.Top && ChildRect.Bottom <= ListRect.Bottom && ChildRect.Left >= ListRect.Left && ChildRect.Right <= ListRect.Right;
343           Если (bFullyVisible)
345             Вызывает FSlateApplication::Get().SetUserFocus( InNavigationEvent.GetUserIndex(), ProximateChild.ToSharedRef(), EFocusCause::Navigation)
352             Записывает в this->bNavigateOnScrollIntoView значение false
354           Иначе
356             Объявляет — const FGeometry& ListGeo = this->GetCachedGeometry();
357             Объявляет — const FGeometry& ChildGeo = ProximateChild->GetCachedGeometry();
358             Объявляет — const float ScrollDelta = this->ComputeScrollDeltaForAlignment(ListGeo, ChildGeo);
360             Если (ScrollDelta != 0.f)
362               Вызывает this->ScrollBy(ListGeo, ScrollDelta, EAllowOverscroll::No)
366             Вызывает FSlateApplication::Get().SetUserFocus( InNavigationEvent.GetUserIndex(), ProximateChild.ToSharedRef(), EFocusCause::Navigation)
371             Вызывает this->CancelScrollIntoView()
374         Иначе
379           Записывает в this->PendingScrollContextWidget значение SourceWidget
380           Записывает в this->PendingProximateNavType значение InNavigationEvent.GetNavigationType()
385   Иначе
389     Записывает в this->PendingScrollContextWidget значение SourceWidget
390     Записывает в this->PendingProximateNavType значение InNavigationEvent.GetNavigationType()
394 Возвращает Reply
```

<a id="sym-601125"></a>

## SCommonTileView::NotifyItemScrolledIntoView

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonTileView.h, строка 397 · function

```
void SCommonTileView::NotifyItemScrolledIntoView()
```

AST · строки 397–421

```
399 Если (!this->bEnableProximateEntryNavigation)
401   Вызывает STileView<ItemType>::NotifyItemScrolledIntoView()
402   Завершает вызов без значения
405 Объявляет — const TSharedPtr<SWidget> Source = this->PendingScrollContextWidget.Pin();
406 Объявляет — const EUINavigation NavType = this->PendingProximateNavType;
407 Вызывает this->PendingScrollContextWidget.Reset()
408 Записывает в this->PendingProximateNavType значение EUINavigation::Invalid
410 Если (Source.IsValid() && NavType != EUINavigation::Invalid)
412   Объявляет — TSharedRef<UE::Slate::Private::FListViewNavigationContext> NavContext = MakeShared<UE::Slate::Private::FListViewNavigationContext>();
414   Записывает в NavContext->SourceWidget значение Source
415   Записывает в NavContext->NavigationType значение NavType
417   Вызывает FSlateApplication::Get().SetPendingNavigationContext(this->UserRequestingScrollIntoView, NavContext)
420 Вызывает STileView<ItemType>::NotifyItemScrolledIntoView()
```

<a id="sym-601126"></a>

## SCommonTileView::OnFocusLost

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonTileView.h, строка 423 · function

```
void SCommonTileView::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 423–430

```
425 Вызывает STileView<ItemType>::OnFocusLost(InFocusEvent)
429 Записывает в this->bNavigateOnScrollIntoView значение false
```

<a id="sym-601127"></a>

## SCommonTileView::OnMouseLeave

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonTileView.h, строка 432 · function

```
void SCommonTileView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 432–442

```
434 Вызывает STileView<ItemType>::OnMouseLeave(MouseEvent)
436 Если (MouseEvent.IsTouchEvent() && this->HasMouseCapture())
440   Записывает в this->bStartedTouchInteraction значение true
```

<a id="sym-601128"></a>

## SCommonTileView::OnTouchMoved

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SCommonTileView.h, строка 444 · function

```
FReply SCommonTileView::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 444–454

```
446 Объявляет — FReply Reply = STileView<ItemType>::OnTouchMoved(MyGeometry, InTouchEvent);
448 Если (Reply.IsEventHandled() && this->HasMouseCapture())
450   Записывает в bScrollToSelectedOnFocus значение false
451   Вызывает Reply.SetUserFocus(this->AsShared())
453 Возвращает Reply
```

<a id="sym-601129"></a>

## SVisualAttachmentBox::Construct

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SVisualAttachmentBox.h, строка 15 · prototype

```
UE_API void SVisualAttachmentBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0600.md#sym-599801)

<a id="sym-601130"></a>

## SVisualAttachmentBox::ComputeDesiredSize

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SVisualAttachmentBox.h, строка 17 · prototype

```
UE_API FVector2D SVisualAttachmentBox::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599804)

<a id="sym-601131"></a>

## SVisualAttachmentBox::OnArrangeChildren

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SVisualAttachmentBox.h, строка 18 · prototype

```
UE_API void SVisualAttachmentBox::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599803)

<a id="sym-601132"></a>

## SVisualAttachmentBox::OnPaint

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SVisualAttachmentBox.h, строка 19 · prototype

```
UE_API int32 SVisualAttachmentBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599805)

<a id="sym-601133"></a>

## SVisualAttachmentBox::SetContentAnchor

Plugins/Runtime/CommonUI/Source/CommonUI/Public/SVisualAttachmentBox.h, строка 21 · prototype

```
UE_API void SVisualAttachmentBox::SetContentAnchor(FVector2D InContentAnchor)
```

[Разбор связанной реализации](symbols-0600.md#sym-599802)

<a id="sym-601134"></a>

## TransitionCurveToCurveEaseFunction

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 60 · function

```
ECurveEaseFunction TransitionCurveToCurveEaseFunction(ETransitionCurve CurveType)
```

AST · строки 60–73

```
62 Выбор ветви — switch (CurveType)
64   Ветка default
65   Ветка ETransitionCurve::Linear
65     Возвращает ECurveEaseFunction::Linear
66   Ветка ETransitionCurve::QuadIn
66     Возвращает ECurveEaseFunction::QuadIn
67   Ветка ETransitionCurve::QuadOut
67     Возвращает ECurveEaseFunction::QuadOut
68   Ветка ETransitionCurve::QuadInOut
68     Возвращает ECurveEaseFunction::QuadInOut
69   Ветка ETransitionCurve::CubicIn
69     Возвращает ECurveEaseFunction::CubicIn
70   Ветка ETransitionCurve::CubicOut
70     Возвращает ECurveEaseFunction::CubicOut
71   Ветка ETransitionCurve::CubicInOut
71     Возвращает ECurveEaseFunction::CubicInOut
```

<a id="sym-601135"></a>

## SCommonAnimatedSwitcher::DECLARE_DELEGATE_OneParam

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 78 · prototype

```
SCommonAnimatedSwitcher::DECLARE_DELEGATE_OneParam(FOnActiveIndexChanged,int32)
```

Явное объявление · строки 78–78

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnActiveIndexChanged,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-601136"></a>

## SCommonAnimatedSwitcher::DECLARE_DELEGATE_OneParam

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 79 · prototype

```
SCommonAnimatedSwitcher::DECLARE_DELEGATE_OneParam(FOnIsTransitioningChanged,bool)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnIsTransitioningChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-601137"></a>

## SCommonAnimatedSwitcher::SLATE_BEGIN_ARGS

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 81 · function

```
SCommonAnimatedSwitcher::SLATE_BEGIN_ARGS(SCommonAnimatedSwitcher)
```

AST · строки 81–89

```
82 Инициализирует — : _InitialIndex(0) , _TransitionType(ECommonSwitcherTransition::FadeOnly) , _TransitionCurveType(ETransitionCurve::CubicInOut) , _TransitionDuration(0.4f) , _TransitionFallbackStrategy(ECommonSwitcherTransitionFallbackStrategy::Previous)
88 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-601138"></a>

## SCommonAnimatedSwitcher::Construct

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 103 · prototype

```
UE_API void SCommonAnimatedSwitcher::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0600.md#sym-599806)

<a id="sym-601139"></a>

## SCommonAnimatedSwitcher::OnPaint

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 105 · prototype

```
UE_API int32 SCommonAnimatedSwitcher::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599807)

<a id="sym-601140"></a>

## SCommonAnimatedSwitcher::TransitionToIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 106 · prototype

```
UE_API void SCommonAnimatedSwitcher::TransitionToIndex(int32 NewWidgetIndex,bool bInstantTransition=false)
```

[Разбор связанной реализации](symbols-0600.md#sym-599808)

<a id="sym-601141"></a>

## SCommonAnimatedSwitcher::GetChildSlot

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 108 · prototype

```
UE_API FSlot * SCommonAnimatedSwitcher::GetChildSlot(int32 SlotIndex)
```

[Разбор связанной реализации](symbols-0600.md#sym-599809)

<a id="sym-601142"></a>

## SCommonAnimatedSwitcher::SetTransition

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 110 · prototype

```
UE_API void SCommonAnimatedSwitcher::SetTransition(float Duration,ETransitionCurve Curve)
```

[Разбор связанной реализации](symbols-0600.md#sym-599810)

<a id="sym-601143"></a>

## SCommonAnimatedSwitcher::SetTransition

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 111 · prototype

```
UE_API void SCommonAnimatedSwitcher::SetTransition(float Duration,ETransitionCurve Curve,ECommonSwitcherTransition NewTransitionType)
```

[Разбор связанной реализации](symbols-0600.md#sym-599811)

<a id="sym-601144"></a>

## SCommonAnimatedSwitcher::SetTransitionType

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 112 · prototype

```
UE_API void SCommonAnimatedSwitcher::SetTransitionType(ECommonSwitcherTransition NewTransitionType)
```

[Разбор связанной реализации](symbols-0600.md#sym-599812)

<a id="sym-601145"></a>

## SCommonAnimatedSwitcher::IsTransitionPlaying

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 114 · prototype

```
UE_API bool SCommonAnimatedSwitcher::IsTransitionPlaying() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599821)

<a id="sym-601146"></a>

## SCommonAnimatedSwitcher::GetPendingActiveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 116 · function

```
TWeakPtr<SWidget> SCommonAnimatedSwitcher::GetPendingActiveWidget() const
```

AST · строки 116–116

```
116 Возвращает PendingActiveWidget
```

<a id="sym-601147"></a>

## SCommonAnimatedSwitcher::GetPendingActiveWidgetIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 117 · function

```
int32 SCommonAnimatedSwitcher::GetPendingActiveWidgetIndex() const
```

AST · строки 117–117

```
117 Возвращает PendingActiveWidgetIndex
```

<a id="sym-601148"></a>

## SCommonAnimatedSwitcher::SetTransitionFallbackStrategy

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 119 · function

```
void SCommonAnimatedSwitcher::SetTransitionFallbackStrategy(const ECommonSwitcherTransitionFallbackStrategy InStrategy)
```

Выполняет присваивание TransitionFallbackStrategy из InStrategy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–119

```
119 Записывает в TransitionFallbackStrategy значение InStrategy
```

<a id="sym-601149"></a>

## SCommonAnimatedSwitcher::GetTransitionFallbackStrategy

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 120 · function

```
ECommonSwitcherTransitionFallbackStrategy SCommonAnimatedSwitcher::GetTransitionFallbackStrategy() const
```

AST · строки 120–120

```
120 Возвращает TransitionFallbackStrategy
```

<a id="sym-601150"></a>

## SCommonAnimatedSwitcher::IsTransitionFallbackEnabled

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 121 · function

```
bool SCommonAnimatedSwitcher::IsTransitionFallbackEnabled() const
```

Результат определяет оператор != для левого операнда TransitionFallbackStrategy и правого операнда ECommonSwitcherTransitionFallbackStrategy::None.

AST · строки 121–121

```
121 Возвращает TransitionFallbackStrategy != ECommonSwitcherTransitionFallbackStrategy::None
```

<a id="sym-601151"></a>

## SCommonAnimatedSwitcher::OnSlotAdded

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 124 · prototype

```
UE_API void SCommonAnimatedSwitcher::OnSlotAdded(int32 AddedIndex)
```

[Разбор связанной реализации](symbols-0600.md#sym-599813)

<a id="sym-601152"></a>

## SCommonAnimatedSwitcher::OnSlotRemoved

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 125 · prototype

```
UE_API void SCommonAnimatedSwitcher::OnSlotRemoved(int32 RemovedIndex,TSharedRef<SWidget> RemovedWidget,bool bWasActiveSlot)
```

[Разбор связанной реализации](symbols-0600.md#sym-599814)

<a id="sym-601153"></a>

## SCommonAnimatedSwitcher::UpdateTransition

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 128 · prototype

```
UE_API EActiveTimerReturnType SCommonAnimatedSwitcher::UpdateTransition(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0600.md#sym-599815)

<a id="sym-601154"></a>

## SCommonAnimatedSwitcher::GetTransitionProgress

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 129 · prototype

```
UE_API float SCommonAnimatedSwitcher::GetTransitionProgress() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599817)

<a id="sym-601155"></a>

## SCommonAnimatedSwitcher::GetTransitionFallbackForIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 130 · prototype

```
UE_API int32 SCommonAnimatedSwitcher::GetTransitionFallbackForIndex(int32 RemovedWidgetIndex) const
```

[Разбор связанной реализации](symbols-0600.md#sym-599818)

<a id="sym-601156"></a>

## SCommonAnimatedSwitcher::TryTransitionFallbackOfPendingWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 131 · prototype

```
UE_API bool SCommonAnimatedSwitcher::TryTransitionFallbackOfPendingWidget()
```

[Разбор связанной реализации](symbols-0600.md#sym-599819)

<a id="sym-601157"></a>

## SCommonAnimatedSwitcher::TryTransitionFallbackOfActiveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Slate/SCommonAnimatedSwitcher.h, строка 132 · prototype

```
UE_API bool SCommonAnimatedSwitcher::TryTransitionFallbackOfActiveWidget(int32 RemovedWidgetIndex)
```

[Разбор связанной реализации](symbols-0600.md#sym-599820)

<a id="sym-601158"></a>

## TTypedTagStaticImpl::AddNativeTag

Plugins/Runtime/CommonUI/Source/CommonUI/Public/UITag.h, строка 21 · function

```
TagT TTypedTagStaticImpl::AddNativeTag(const FString & TagBody)
```

AST · строки 21–44

```
23 Если (!ensure(!TagBody.IsEmpty()))
25   Возвращает TagT()
28 Объявляет — FString TagStr;
29 Объявляет — FString RootTagStr = FString::Printf(TEXT("%s."), TagT::GetRootTagStr());
30 Если (!TagBody.StartsWith(RootTagStr))
32   Записывает в TagStr значение RootTagStr + TagBody
34 Иначе
36   Записывает в TagStr значение TagBody
37   Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
38     Вызывает ensureAlwaysMsgf(false, TEXT("Passed unnecessary prefix [%s] when creating a tag of type [%s] with the body [%s]"), *RootTagStr, TNameOf<TagT>::GetName(), *TagBody)
43 Возвращает UGameplayTagsManager::Get().AddNativeGameplayTag(FName(*TagStr))
```

<a id="sym-601159"></a>

## TTypedTagStaticImpl::FindFromString_DebugOnly

Plugins/Runtime/CommonUI/Source/CommonUI/Public/UITag.h, строка 48 · function

```
TagT TTypedTagStaticImpl::FindFromString_DebugOnly(const FString & PartialTagName)
```

AST · строки 48–51

```
50 Возвращает UGameplayTagsManager::Get().FindGameplayTagFromPartialString_Slow(PartialTagName)
```

<a id="sym-601160"></a>

## TTypedTagStaticImpl::ExportTextItem

Plugins/Runtime/CommonUI/Source/CommonUI/Public/UITag.h, строка 54 · function

```
bool TTypedTagStaticImpl::ExportTextItem(const TagT & Tag,FString & ValueStr,int32 PortFlags)
```

AST · строки 54–58

```
56 Обновляет ValueStr операцией += с Tag.GetTagName().ToString()
57 Возвращает true
```

<a id="sym-601161"></a>

## TTypedTagStaticImpl::TryConvert

Plugins/Runtime/CommonUI/Source/CommonUI/Public/UITag.h, строка 60 · function

```
TagT TTypedTagStaticImpl::TryConvert(FGameplayTag VanillaTag,bool bChecked)
```

AST · строки 60–71

```
62 Если (VanillaTag.MatchesTag(StaticImpl.RootTag))
64   Возвращает TagT(VanillaTag)
66 Иначе
66   Если (VanillaTag.IsValid() && bChecked)
68     Вызывает check(false)
70 Возвращает TagT()
```

<a id="sym-601162"></a>

## TTypedTagStaticImpl::TTypedTagStaticImpl

Plugins/Runtime/CommonUI/Source/CommonUI/Public/UITag.h, строка 73 · function

```
TTypedTagStaticImpl::TTypedTagStaticImpl()
```

AST · строки 73–81

```
75 Вызывает LLM_SCOPE(ELLMTag::UI)
76 Записывает в OnLastChanceToAddNativeTagsHandle значение UGameplayTagsManager::CallOrRegister_OnAddNativeTagsDelegate( FSimpleMulticastDelegate::FDelegate::CreateLambda([this]() { StaticImpl.RootTag = UGameplayTagsManager::Get().AddNativeGameplayTag(TagT::GetRootTagStr()); }))
```

<a id="sym-601163"></a>

## TTypedTagStaticImpl::TTypedTagStaticImpl::__anon159510930102

Plugins/Runtime/CommonUI/Source/CommonUI/Public/UITag.h, строка 78 · function

```
TTypedTagStaticImpl::TTypedTagStaticImpl::__anon159510930102()
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [this]
79 Записывает в StaticImpl.RootTag значение UGameplayTagsManager::Get().AddNativeGameplayTag(TagT::GetRootTagStr())
```

<a id="sym-601164"></a>

## TTypedTagStaticImpl::~TTypedTagStaticImpl

Plugins/Runtime/CommonUI/Source/CommonUI/Public/UITag.h, строка 83 · function

```
TTypedTagStaticImpl::~TTypedTagStaticImpl()
```

Передаёт управление UGameplayTagsManager::UnregisterNativeTagDelegate с аргументами OnLastChanceToAddNativeTagsHandle. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает UGameplayTagsManager::UnregisterNativeTagDelegate(OnLastChanceToAddNativeTagsHandle)
```

<a id="sym-601165"></a>

## FGlobalUITags::AddTags

Plugins/Runtime/CommonUI/Source/CommonUI/Public/UITag.h, строка 163 · function

```
void FGlobalUITags::AddTags()
```

AST · строки 163–171

```
165 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
167 Записывает в UIAction_Cancel значение FUIActionTag::AddNativeTag(TEXT("Cancel"))
168 Записывает в UIAction_Confirm значение FUIActionTag::AddNativeTag(TEXT("Confirm"))
169 Записывает в UIAction_PreviousTab значение FUIActionTag::AddNativeTag(TEXT("PreviousTab"))
170 Записывает в UIAction_NextTab значение FUIActionTag::AddNativeTag(TEXT("NextTab"))
```

<a id="sym-601166"></a>

## FGlobalUITags::Get

Plugins/Runtime/CommonUI/Source/CommonUI/Public/UITag.h, строка 173 · function

```
const FGlobalUITags & FGlobalUITags::Get()
```

Границы Ctags · строки 173–173

```
173 Возвращает GUITags
```

<a id="sym-601167"></a>

## TWidgetFactory::OwningObjectAsGameInstance

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 18 · function

```
UGameInstance * TWidgetFactory::OwningObjectAsGameInstance() const
```

AST · строки 18–18

```
18 Возвращает Cast<UGameInstance>(OuterGetter())
```

<a id="sym-601168"></a>

## TWidgetFactory::OwningObjectAsWorld

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 19 · function

```
UWorld * TWidgetFactory::OwningObjectAsWorld() const
```

AST · строки 19–19

```
19 Возвращает Cast<UWorld>(OuterGetter())
```

<a id="sym-601169"></a>

## TWidgetFactory::OwningObjectAsPlayerController

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 20 · function

```
APlayerController * TWidgetFactory::OwningObjectAsPlayerController() const
```

AST · строки 20–20

```
20 Возвращает Cast<APlayerController>(OuterGetter())
```

<a id="sym-601170"></a>

## TWidgetFactory::TWidgetFactory

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 25 · prototype

```
TWidgetFactory::TWidgetFactory()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-601171"></a>

## TWidgetFactory::TWidgetFactory

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 26 · function

```
TWidgetFactory::TWidgetFactory(UWidget & InOwningWidget,TSubclassOf<WidgetType> InWidgetClass,TFunction<UObject * (void)> && InOuterGetter,bool InTrackActiveWidgets=false)
```

AST · строки 26–33

```
27 Инициализирует — : OwningWidget(&InOwningWidget) , WidgetClass(InWidgetClass) , OuterGetter(MoveTemp(InOuterGetter)) , bTrackActiveWidgets(InTrackActiveWidgets)
32 Вызывает ensure(WidgetClass)
```

<a id="sym-601172"></a>

## TWidgetFactory::TWidgetFactory

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 35 · function

```
TWidgetFactory::TWidgetFactory(TWidgetFactory && Other)
```

AST · строки 35–49

```
36 Инициализирует — : ActiveWidgets(MoveTemp(Other.ActiveWidgets)) , InactiveWidgets(MoveTemp(Other.InactiveWidgets)) , CachedSlateWidgets(MoveTemp(Other.CachedSlateWidgets)) , OwningWidget(Other.OwningWidget) , WidgetClass(Other.WidgetClass) , OuterGetter(MoveTemp(Other.OuterGetter))
43 Вызывает Other.ActiveWidgets.Empty()
44 Вызывает Other.InactiveWidgets.Empty()
45 Вызывает Other.OwningWidget.Reset()
46 Записывает в Other.WidgetClass значение nullptr
47 Записывает в Other.OuterGetter значение nullptr
48 Записывает в Other.bTrackActiveWidgets значение false
```

<a id="sym-601173"></a>

## TWidgetFactory::~TWidgetFactory

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 51 · function

```
TWidgetFactory::~TWidgetFactory()
```

AST · строки 51–56

```
53 Вызывает ensureMsgf(ActiveWidgets.Num() == 0, TEXT("TWidgetFactory: ActiveWidgets not empty! Please check your usage: \n\tAre you overriding ReleaseSlateResources and calling Reset in your User Widget?"))
54 Вызывает ensureMsgf(InactiveWidgets.Num() == 0, TEXT("TWidgetFactory: InactiveWidgets not empty! Please check your usage: \n\tAre you overriding ReleaseSlateResources and calling Reset in your User Widget?"))
55 Вызывает ensureMsgf(CachedSlateWidgets.Num() == 0, TEXT("TWidgetFactory: CachedSlateWidgets not empty! Please check your usage: \n\tAre you overriding ReleaseSlateResources and calling Reset in your User Widget?"))
```

<a id="sym-601174"></a>

## TWidgetFactory::operator =

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 58 · function

```
TWidgetFactory & TWidgetFactory::operator =(TWidgetFactory && Other)
```

Границы Ctags · строки 58–77

```
60 Записывает в ActiveWidgets значение MoveTemp(Other.ActiveWidgets)
61 Записывает в InactiveWidgets значение MoveTemp(Other.InactiveWidgets)
62 Записывает в CachedSlateWidgets значение MoveTemp(Other.CachedSlateWidgets)
63 Записывает в OwningWidget значение Other.OwningWidget
64 Записывает в WidgetClass значение Other.WidgetClass
65 Записывает в OuterGetter значение MoveTemp(Other.OuterGetter)
66 Записывает в bTrackActiveWidgets значение Other.bTrackActiveWidgets
68 Вызывает Other.ActiveWidgets.Empty()
69 Вызывает Other.InactiveWidgets.Empty()
70 Вызывает Other.CachedSlateWidgets.Empty()
71 Вызывает Other.OwningWidget.Reset()
72 Записывает в Other.WidgetClass значение nullptr
73 Записывает в Other.OuterGetter значение nullptr
74 Записывает в Other.bTrackActiveWidgets значение false
76 Возвращает *this
```

<a id="sym-601175"></a>

## TWidgetFactory::IsInitialized

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 79 · function

```
bool TWidgetFactory::IsInitialized() const
```

AST · строки 79–82

```
81 Возвращает WidgetClass && OuterGetter != nullptr
```

<a id="sym-601176"></a>

## TWidgetFactory::GetActiveWidgets

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 84 · function

```
const TArray<WidgetType * > & TWidgetFactory::GetActiveWidgets() const
```

Границы Ctags · строки 84–84

```
84 Возвращает ActiveWidgets
```

<a id="sym-601177"></a>

## TWidgetFactory::PreConstruct

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 86 · function

```
void TWidgetFactory::PreConstruct(int32 Num)
```

AST · строки 86–119

```
88 Ветка препроцессора — #if ENABLE_WIDGET_FACTORY_POOLING
89   Если (!OuterGetter)
91     Завершает вызов без значения
94   Цикл — for (int32 i = 0; i < Num; ++i)
96     Если (WidgetClass)
98       Объявляет — WidgetType* NewWidget = nullptr;
99       Если (UWorld* World = OwningObjectAsWorld())
101         Записывает в NewWidget значение CreateWidget<WidgetType>(World, WidgetClass)
103       Иначе
103         Если (UGameInstance* GameIn = OwningObjectAsGameInstance())
105           Записывает в NewWidget значение CreateWidget<WidgetType>(GameIn, WidgetClass)
107         Иначе
107           Если (APlayerController* PC = OwningObjectAsPlayerController())
109             Записывает в NewWidget значение CreateWidget<WidgetType>(PC, WidgetClass)
112       Если (NewWidget)
114         Вызывает InactiveWidgets.Add(NewWidget)
```

<a id="sym-601178"></a>

## TWidgetFactory::Acquire

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 122 · function

```
WidgetType * TWidgetFactory::Acquire()
```

AST · строки 122–169

```
124 Объявляет — WidgetType* Result = InactiveWidgets.Num() > 0 ? InactiveWidgets.Pop().Get() : nullptr;
126 Вызывает check(WidgetClass)
127 Если (!Result && OuterGetter)
129   Если (UWorld* World = OwningObjectAsWorld())
131     Записывает в Result значение CreateWidget<WidgetType>(World, WidgetClass)
133   Иначе
133     Если (UGameInstance* GameIn = OwningObjectAsGameInstance())
135       Записывает в Result значение CreateWidget<WidgetType>(GameIn, WidgetClass)
137     Иначе
137       Если (APlayerController* PC = OwningObjectAsPlayerController())
139         Записывает в Result значение CreateWidget<WidgetType>(PC, WidgetClass)
141       Иначе
143         Вызывает checkNoEntry()
147 Вызывает check(Result)
149 Ветка препроцессора — #if WITH_EDITOR
150   Если (OwningWidget.IsValid())
152     Вызывает Result->SetDesignerFlags(OwningWidget->GetDesignerFlags())
156 Ветка препроцессора — #if ENABLE_WIDGET_FACTORY_POOLING
157   Если (bTrackActiveWidgets)
159     Вызывает ActiveWidgets.Add(Result)
163 Если (Result->template Implements<UCommonPoolableWidgetInterface>())
165   Вызывает ICommonPoolableWidgetInterface::Execute_OnAcquireFromPool(Result)
168 Возвращает Result
```

<a id="sym-601179"></a>

## TWidgetFactory::Release

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 172 · function

```
void TWidgetFactory::Release(WidgetType * Widget)
```

AST · строки 172–192

```
174 Если (Widget->template Implements<UCommonPoolableWidgetInterface>())
176   Вызывает ICommonPoolableWidgetInterface::Execute_OnReleaseToPool(Widget)
178 Ветка препроцессора — #if ENABLE_WIDGET_FACTORY_POOLING
179   Если (bTrackActiveWidgets)
181     Объявляет — const int32 NumRemoved = ActiveWidgets.Remove(Widget);
182     Если (NumRemoved > 0)
184       Вызывает InactiveWidgets.Push(Widget)
187   Иначе
189     Вызывает InactiveWidgets.Push(Widget)
```

<a id="sym-601180"></a>

## TWidgetFactory::Reset

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 194 · function

```
void TWidgetFactory::Reset(const bool bReleaseSlate=false,const bool bMoveToInactive=false)
```

AST · строки 194–225

```
196 Если (bTrackActiveWidgets)
198   Если (!IsEngineExitRequested())
200     Перебор — for (WidgetType* Widget : ActiveWidgets)
202       Если (Widget && Widget->template Implements<UCommonPoolableWidgetInterface>())
204         Вызывает ICommonPoolableWidgetInterface::Execute_OnReleaseToPool(Widget)
210 Если (!bMoveToInactive)
212   Вызывает InactiveWidgets.Empty()
214 Иначе
216   Вызывает InactiveWidgets.Append(ActiveWidgets)
219 Вызывает ActiveWidgets.Empty()
221 Если (bReleaseSlate)
223   Вызывает CachedSlateWidgets.Reset()
```

<a id="sym-601181"></a>

## TWidgetFactory::AddReferencedObjects

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 227 · function

```
void TWidgetFactory::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 227–234

```
229 Если (bTrackActiveWidgets)
231   Вызывает Collector.AddReferencedObjects<WidgetType>(ActiveWidgets, OwningWidget.Get())
233 Вызывает Collector.AddReferencedObjects<WidgetType>(InactiveWidgets, OwningWidget.Get())
```

<a id="sym-601182"></a>

## TWidgetFactory::GetReferencerName

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 235 · function

```
FString TWidgetFactory::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "TWidgetFactory". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает TEXT("TWidgetFactory")
```

<a id="sym-601183"></a>

## TWidgetFactory::TakeAndCacheWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 242 · function

```
TSharedRef<DerivedWidgetType> TWidgetFactory::TakeAndCacheWidget(WidgetType * Key,ConstructMethodType ConstructMethod)
```

AST · строки 242–251

```
244 Объявляет — TSharedPtr<SWidget>& Cache = CachedSlateWidgets.FindOrAdd(Key);
245 Если (!Cache.IsValid())
247   Записывает в Cache значение Key->template TakeDerivedWidget<DerivedWidgetType>(ConstructMethod)
250 Возвращает StaticCastSharedRef<DerivedWidgetType>(Cache.ToSharedRef())
```

<a id="sym-601184"></a>

## TWidgetFactory::TakeAndCacheRow

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 256 · function

```
TSharedRef<DerivedWidgetType> TWidgetFactory::TakeAndCacheRow(WidgetType * Key,const TSharedRef<STableViewBase> & DestinationTable)
```

AST · строки 256–272

```
258 Объявляет — TSharedPtr<SWidget>& Cache = CachedSlateWidgets.FindOrAdd(Key);
259 Если (!Cache.IsValid())
261   Записывает в Cache значение Key->template TakeDerivedWidget<DerivedWidgetType>( [DestinationTable](UUserWidget* Widget, TSharedRef<SWidget> SafeContent) { return SNew(DerivedWidgetType, DestinationTable, Widget) [ SafeContent ]; })
271 Возвращает StaticCastSharedRef<DerivedWidgetType>(Cache.ToSharedRef())
```

<a id="sym-601185"></a>

## TWidgetFactory::TakeAndCacheRow::__anon475ecaf50102

Plugins/Runtime/CommonUI/Source/CommonUI/Public/WidgetFactory.h, строка 263 · function

```
TWidgetFactory::TakeAndCacheRow::__anon475ecaf50102(UUserWidget* Widget, TSharedRef<SWidget> SafeContent)
```

Лямбда AST · строки 263–268

```
262 Захват лямбды — [DestinationTable]
264 Возвращает SNew(DerivedWidgetType, DestinationTable, Widget) [ SafeContent ]
```

<a id="sym-601186"></a>

## UCommonActivatableWidgetContainerBase::UCommonActivatableWidgetContainerBase

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 29 · prototype

```
UE_API UCommonActivatableWidgetContainerBase::UCommonActivatableWidgetContainerBase(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0600.md#sym-599823)

<a id="sym-601187"></a>

## UCommonActivatableWidgetContainerBase::AddWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 33 · function

```
ActivatableWidgetT * UCommonActivatableWidgetContainerBase::AddWidget(TSubclassOf<UCommonActivatableWidget> ActivatableWidgetClass)
```

AST · строки 33–41

```
36 Если (ActivatableWidgetClass && ActivatableWidgetClass->IsChildOf<ActivatableWidgetT>())
38   Возвращает Cast<ActivatableWidgetT>(AddWidgetInternal(ActivatableWidgetClass, [](UCommonActivatableWidget&) {}))
40 Возвращает nullptr
```

<a id="sym-601188"></a>

## UCommonActivatableWidgetContainerBase::AddWidget::__anon0bca7eef0102

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 38 · function

```
UCommonActivatableWidgetContainerBase::AddWidget::__anon0bca7eef0102(UCommonActivatableWidget&)
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — []
38 Пустое тело функции.
```

<a id="sym-601189"></a>

## UCommonActivatableWidgetContainerBase::AddWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 49 · function

```
ActivatableWidgetT * UCommonActivatableWidgetContainerBase::AddWidget(TSubclassOf<UCommonActivatableWidget> ActivatableWidgetClass,TFunctionRef<void (ActivatableWidgetT &)> InstanceInitFunc)
```

AST · строки 49–60

```
52 Если (ActivatableWidgetClass && ActivatableWidgetClass->IsChildOf<ActivatableWidgetT>())
54   Возвращает Cast<ActivatableWidgetT>(AddWidgetInternal(ActivatableWidgetClass, [&InstanceInitFunc] (UCommonActivatableWidget& WidgetInstance) { InstanceInitFunc(*CastChecked<ActivatableWidgetT>(&WidgetInstance)); }))
59 Возвращает nullptr
```

<a id="sym-601190"></a>

## UCommonActivatableWidgetContainerBase::AddWidget::__anon0bca7eef0202

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 55 · function

```
UCommonActivatableWidgetContainerBase::AddWidget::__anon0bca7eef0202(UCommonActivatableWidget& WidgetInstance)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [&InstanceInitFunc]
56 Вызывает InstanceInitFunc(*CastChecked<ActivatableWidgetT>(&WidgetInstance))
```

<a id="sym-601191"></a>

## UCommonActivatableWidgetContainerBase::AddWidgetInstance

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 68 · prototype

```
UE_API void UCommonActivatableWidgetContainerBase::AddWidgetInstance(UCommonActivatableWidget & ActivatableWidget)
```

[Разбор связанной реализации](symbols-0600.md#sym-599824)

Комментарий исходника

```
Adds an activatable widget instance to the container. 
This instance is not pooled in any way by the stack and responsibility for ownership lies with the original creator of the widget.

NOTE: In general, it is *strongly* recommended that you opt for the class-based AddWidget above. This one is mostly just here for legacy support.
```

<a id="sym-601192"></a>

## UCommonActivatableWidgetContainerBase::RemoveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 70 · prototype

```
UE_API void UCommonActivatableWidgetContainerBase::RemoveWidget(UCommonActivatableWidget & WidgetToRemove)
```

[Разбор связанной реализации](symbols-0600.md#sym-599828)

<a id="sym-601193"></a>

## UCommonActivatableWidgetContainerBase::GetActiveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 73 · prototype

```
UE_API UCommonActivatableWidget * UCommonActivatableWidgetContainerBase::GetActiveWidget() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599825)

<a id="sym-601194"></a>

## UCommonActivatableWidgetContainerBase::GetWidgetList

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 75 · function

```
const TArray<UCommonActivatableWidget * > & UCommonActivatableWidgetContainerBase::GetWidgetList() const
```

Границы Ctags · строки 75–75

```
75 Возвращает WidgetList
```

<a id="sym-601195"></a>

## UCommonActivatableWidgetContainerBase::GetNumWidgets

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 77 · prototype

```
UE_API int32 UCommonActivatableWidgetContainerBase::GetNumWidgets() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599826)

<a id="sym-601196"></a>

## UCommonActivatableWidgetContainerBase::ClearWidgets

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 80 · prototype

```
UE_API void UCommonActivatableWidgetContainerBase::ClearWidgets()
```

[Разбор связанной реализации](symbols-0600.md#sym-599829)

<a id="sym-601197"></a>

## UCommonActivatableWidgetContainerBase::SetTransitionDuration

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 83 · prototype

```
UE_API void UCommonActivatableWidgetContainerBase::SetTransitionDuration(float Duration)
```

[Разбор связанной реализации](symbols-0600.md#sym-599845)

<a id="sym-601198"></a>

## UCommonActivatableWidgetContainerBase::GetTransitionDuration

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 85 · prototype

```
UE_API float UCommonActivatableWidgetContainerBase::GetTransitionDuration() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599846)

<a id="sym-601199"></a>

## UCommonActivatableWidgetContainerBase::DECLARE_EVENT_OneParam

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 87 · prototype

```
UCommonActivatableWidgetContainerBase::DECLARE_EVENT_OneParam(UCommonActivatableWidgetContainerBase,FOnDisplayedWidgetChanged,UCommonActivatableWidget *)
```

Явное объявление · строки 87–87

```
Объявляет событие. Аргументы объявления — (UCommonActivatableWidgetContainerBase,FOnDisplayedWidgetChanged,UCommonActivatableWidget *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-601200"></a>

## UCommonActivatableWidgetContainerBase::OnDisplayedWidgetChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 88 · function

```
FOnDisplayedWidgetChanged & UCommonActivatableWidgetContainerBase::OnDisplayedWidgetChanged() const
```

Границы Ctags · строки 88–88

```
88 Возвращает OnDisplayedWidgetChangedEvent
```

<a id="sym-601201"></a>

## UCommonActivatableWidgetContainerBase::DECLARE_EVENT_TwoParams

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 90 · prototype

```
UCommonActivatableWidgetContainerBase::DECLARE_EVENT_TwoParams(UCommonActivatableWidgetContainerBase,FTransitioningChanged,UCommonActivatableWidgetContainerBase *,bool)
```

Явное объявление · строки 90–90

```
Объявляет событие. Аргументы объявления — (UCommonActivatableWidgetContainerBase,FTransitioningChanged,UCommonActivatableWidgetContainerBase *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-601202"></a>

## UCommonActivatableWidgetContainerBase::RebuildWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 94 · prototype

```
UE_API TSharedRef<SWidget> UCommonActivatableWidgetContainerBase::RebuildWidget()
```

[Разбор связанной реализации](symbols-0600.md#sym-599830)

<a id="sym-601203"></a>

## UCommonActivatableWidgetContainerBase::ReleaseSlateResources

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 95 · prototype

```
UE_API void UCommonActivatableWidgetContainerBase::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0600.md#sym-599831)

<a id="sym-601204"></a>

## UCommonActivatableWidgetContainerBase::OnWidgetRebuilt

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 96 · prototype

```
UE_API void UCommonActivatableWidgetContainerBase::OnWidgetRebuilt()
```

[Разбор связанной реализации](symbols-0600.md#sym-599832)

<a id="sym-601205"></a>

## UCommonActivatableWidgetContainerBase::OnWidgetAddedToList

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 98 · function

```
void UCommonActivatableWidgetContainerBase::OnWidgetAddedToList(UCommonActivatableWidget & AddedWidget)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–98

```
98 Вызывает unimplemented()
```

<a id="sym-601206"></a>

## UCommonActivatableWidgetContainerBase::SetSwitcherIndex

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 100 · prototype

```
UE_API void UCommonActivatableWidgetContainerBase::SetSwitcherIndex(int32 TargetIndex,bool bInstantTransition=false)
```

[Разбор связанной реализации](symbols-0600.md#sym-599833)

<a id="sym-601207"></a>

## UCommonActivatableWidgetContainerBase::GetPaletteCategory

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 103 · prototype

```
UE_API const FText UCommonActivatableWidgetContainerBase::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0600.md#sym-599834)

<a id="sym-601208"></a>

## UCommonActivatableWidgetContainerBase::BP_AddWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 157 · prototype

```
UE_API UCommonActivatableWidget * UCommonActivatableWidgetContainerBase::BP_AddWidget(TSubclassOf<UCommonActivatableWidget> ActivatableWidgetClass)
```

[Разбор связанной реализации](symbols-0600.md#sym-599835)

Комментарий исходника

```
Adds a widget of the given class to the container. 
Note that all widgets added to the container are pooled, so the caller should not try to cache and re-use the created widget.

It is possible for multiple instances of the same class to be added to the container at once, so any instance created in the past
is not guaranteed to be the one returned this time.

So in practice, you should not trust that any prior state has been retained on the returned widget, and establish all appropriate properties every time.
```

<a id="sym-601209"></a>

## UCommonActivatableWidgetContainerBase::RemoveWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 160 · prototype

```
UE_API void UCommonActivatableWidgetContainerBase::RemoveWidget(UCommonActivatableWidget * WidgetToRemove)
```

[Разбор связанной реализации](symbols-0600.md#sym-599827)

<a id="sym-601210"></a>

## UCommonActivatableWidgetContainerBase::AddWidgetInternal

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 162 · prototype

```
UE_API UCommonActivatableWidget * UCommonActivatableWidgetContainerBase::AddWidgetInternal(TSubclassOf<UCommonActivatableWidget> ActivatableWidgetClass,TFunctionRef<void (UCommonActivatableWidget &)> InitFunc)
```

[Разбор связанной реализации](symbols-0600.md#sym-599837)

<a id="sym-601211"></a>

## UCommonActivatableWidgetContainerBase::RegisterInstanceInternal

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 163 · prototype

```
UE_API void UCommonActivatableWidgetContainerBase::RegisterInstanceInternal(UCommonActivatableWidget & NewWidget)
```

[Разбор связанной реализации](symbols-0600.md#sym-599838)

<a id="sym-601212"></a>

## UCommonActivatableWidgetContainerBase::HandleSwitcherIsTransitioningChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 165 · prototype

```
UE_API void UCommonActivatableWidgetContainerBase::HandleSwitcherIsTransitioningChanged(bool bIsTransitioning)
```

[Разбор связанной реализации](symbols-0600.md#sym-599839)

<a id="sym-601213"></a>

## UCommonActivatableWidgetContainerBase::HandleActiveIndexChanged

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 166 · prototype

```
UE_API void UCommonActivatableWidgetContainerBase::HandleActiveIndexChanged(int32 ActiveWidgetIndex)
```

[Разбор связанной реализации](symbols-0600.md#sym-599843)

<a id="sym-601214"></a>

## UCommonActivatableWidgetContainerBase::HandleActiveWidgetDeactivated

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 167 · prototype

```
UE_API void UCommonActivatableWidgetContainerBase::HandleActiveWidgetDeactivated(UCommonActivatableWidget * DeactivatedWidget)
```

[Разбор связанной реализации](symbols-0600.md#sym-599840)

<a id="sym-601215"></a>

## UCommonActivatableWidgetContainerBase::ReleaseWidget

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 182 · prototype

```
UE_API void UCommonActivatableWidgetContainerBase::ReleaseWidget(const TSharedRef<SWidget> & WidgetToRelease)
```

[Разбор связанной реализации](symbols-0600.md#sym-599841)

Комментарий исходника

```
This is a bit hairy and very edge-casey, but a necessary measure to ensure expected Slate interaction behavior.

Since we immediately remove slots from our switcher in response to changes to the active index of the switcher, we can
wind up confusing the HittestGrid for that frame. The grid (correctly) thinks the widget at the previously displayed index is what it
should interact with, but it skips it because we've already released all references and destroyed it. This causes pointer
input (most importantly the synthetic mouse move) to fall through our container for that frame, potentially triggering interactions
with elements that, as far as any user can tell, were never actually visible!

So, when we remove a slot, we hold a reference to the SWidget in that slot for a single frame, to ensure hittest grid integrity.
This does delay destruction of the removed SObjectWidget by one frame, but that does not present any discernable issue,
as it's no different from any other inactive widget within a switcher.
```

<a id="sym-601216"></a>

## UCommonActivatableWidgetStack::GetRootContent

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 208 · prototype

```
UE_API UCommonActivatableWidget * UCommonActivatableWidgetStack::GetRootContent() const
```

[Разбор связанной реализации](symbols-0600.md#sym-599847)

<a id="sym-601217"></a>

## UCommonActivatableWidgetStack::SynchronizeProperties

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 211 · prototype

```
UE_API void UCommonActivatableWidgetStack::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0600.md#sym-599848)

<a id="sym-601218"></a>

## UCommonActivatableWidgetStack::OnWidgetAddedToList

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 212 · prototype

```
UE_API void UCommonActivatableWidgetStack::OnWidgetAddedToList(UCommonActivatableWidget & AddedWidget)
```

[Разбор связанной реализации](symbols-0600.md#sym-599849)

<a id="sym-601219"></a>

## UCommonActivatableWidgetQueue::OnWidgetAddedToList

Plugins/Runtime/CommonUI/Source/CommonUI/Public/Widgets/CommonActivatableWidgetContainer.h, строка 240 · prototype

```
UE_API void UCommonActivatableWidgetQueue::OnWidgetAddedToList(UCommonActivatableWidget & AddedWidget)
```

[Разбор связанной реализации](symbols-0600.md#sym-599850)

<a id="sym-601220"></a>

## UAssetDefinition_CommonGenericInputActionDataTable::GetAssetDisplayName

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/AssetDefinition_CommonGenericInputActionDataTable.h, строка 14 · function

```
FText UAssetDefinition_CommonGenericInputActionDataTable::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_CommonGenericInputActionDataTable", "Common UI InputActionDataTable". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_CommonGenericInputActionDataTable", "Common UI InputActionDataTable")
```

<a id="sym-601221"></a>

## UAssetDefinition_CommonGenericInputActionDataTable::GetAssetColor

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/AssetDefinition_CommonGenericInputActionDataTable.h, строка 15 · function

```
FLinearColor UAssetDefinition_CommonGenericInputActionDataTable::GetAssetColor() const
```

Возвращает результат FColor с аргументами 139.f, 69.f, 19.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(139.f, 69.f, 19.f)
```

<a id="sym-601222"></a>

## UAssetDefinition_CommonGenericInputActionDataTable::GetAssetClass

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/AssetDefinition_CommonGenericInputActionDataTable.h, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CommonGenericInputActionDataTable::GetAssetClass() const
```

Возвращает результат UCommonGenericInputActionDataTable::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает UCommonGenericInputActionDataTable::StaticClass()
```

<a id="sym-601223"></a>

## UAssetDefinition_CommonGenericInputActionDataTable::GetAssetCategories

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/AssetDefinition_CommonGenericInputActionDataTable.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CommonGenericInputActionDataTable::GetAssetCategories() const
```

AST · строки 17–24

```
19 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Data, NSLOCTEXT("AssetDefinition", "AssetDefinition_CommonGenericInputActionDataTableSubMenu", "Data Table"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-601224"></a>

## UCommonGenericInputActionDataTableFactory::UCommonGenericInputActionDataTableFactory

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonGenericInputActionDataTableFactory.cpp, строка 8 · function

```
UCommonGenericInputActionDataTableFactory::UCommonGenericInputActionDataTableFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–14

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в bCreateNew значение true
12 Записывает в bEditAfterNew значение true
13 Записывает в SupportedClass значение UCommonGenericInputActionDataTable::StaticClass()
```

<a id="sym-601225"></a>

## UCommonGenericInputActionDataTableFactory::FactoryCreateNew

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonGenericInputActionDataTableFactory.cpp, строка 16 · function

```
UObject * UCommonGenericInputActionDataTableFactory::FactoryCreateNew(UClass * Class,UObject * Parent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 16–20

```
18 Вызывает check(Class && Class->IsChildOf(UCommonGenericInputActionDataTable::StaticClass()))
19 Возвращает NewObject<UCommonGenericInputActionDataTable>(Parent, Class, Name, Flags)
```

<a id="sym-601226"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonUIEditorModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FCommonUIEditorModule,CommonUIEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-601227"></a>

## FCommonUIEditorModule::StartupModule

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonUIEditorModule.cpp, строка 12 · function

```
void FCommonUIEditorModule::StartupModule()
```

AST · строки 12–21

```
14 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
15 Вызывает PropertyModule.RegisterCustomClassLayout( TEXT("CommonVideoPlayer"), FOnGetDetailCustomizationInstance::CreateStatic(&FCommonVideoPlayerCustomization::MakeInstance))
19 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FUITag::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FGameplayTagCustomizationPublic::MakeInstance))
20 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FUIActionTag::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FGameplayTagCustomizationPublic::MakeInstance))
```

<a id="sym-601228"></a>

## FCommonUIEditorModule::ShutdownModule

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonUIEditorModule.cpp, строка 23 · function

```
void FCommonUIEditorModule::ShutdownModule()
```

AST · строки 23–38

```
25 Если (!UObjectInitialized())
27   Завершает вызов без значения
31 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
33   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
34   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("CommonVideoPlayer"))
35   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("UITag"))
36   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("UIActionTag"))
```

<a id="sym-601229"></a>

## FCommonVideoPlayerCustomization::MakeInstance

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> FCommonVideoPlayerCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShareable(new FCommonVideoPlayerCustomization())
```

<a id="sym-601230"></a>

## FCommonVideoPlayerCustomization::CustomizeDetails

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 23 · function

```
void FCommonVideoPlayerCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 23–93

```
25 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
26 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
27 Если (Objects.Num() != 1)
29   Завершает вызов без значения
31 Записывает в VideoPlayer значение Cast<UCommonVideoPlayer>(Objects[0].Get())
32 Если (!VideoPlayer.IsValid())
34   Завершает вызов без значения
37 Объявляет — FTransportControlArgs TransportControlArgs;
38 Вызывает TransportControlArgs.OnBackwardEnd.BindSP(this, &FCommonVideoPlayerCustomization::HandleGoToStartClicked)
39 Вызывает TransportControlArgs.OnBackwardStep.BindSP(this, &FCommonVideoPlayerCustomization::HandleBackwardStep)
40 Вызывает TransportControlArgs.OnBackwardPlay.BindSP(this, &FCommonVideoPlayerCustomization::HandleReverseClicked)
41 Вызывает TransportControlArgs.OnForwardPlay.BindSP(this, &FCommonVideoPlayerCustomization::HandlePlayClicked)
42 Вызывает TransportControlArgs.OnForwardStep.BindSP(this, &FCommonVideoPlayerCustomization::HandleForwardStep)
43 Вызывает TransportControlArgs.OnForwardEnd.BindSP(this, &FCommonVideoPlayerCustomization::HandleGoToEndClicked)
44 Вызывает TransportControlArgs.OnGetPlaybackMode.BindSP(this, &FCommonVideoPlayerCustomization::GetPlaybackMode)
46 Вызывает TransportControlArgs.WidgetsToCreate.Emplace(ETransportControlWidgetType::BackwardEnd)
47 Вызывает TransportControlArgs.WidgetsToCreate.Emplace(ETransportControlWidgetType::BackwardStep)
48 Вызывает TransportControlArgs.WidgetsToCreate.Emplace(ETransportControlWidgetType::BackwardPlay)
49 Вызывает TransportControlArgs.WidgetsToCreate.Emplace(ETransportControlWidgetType::ForwardPlay)
50 Вызывает TransportControlArgs.WidgetsToCreate.Emplace(ETransportControlWidgetType::ForwardStep)
51 Вызывает TransportControlArgs.WidgetsToCreate.Emplace(ETransportControlWidgetType::ForwardEnd)
52 Вызывает TransportControlArgs.WidgetsToCreate.Emplace(FOnMakeTransportWidget::CreateSP(this, &FCommonVideoPlayerCustomization::HandleCreateMuteToggleWidget))
54 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::Get().LoadModuleChecked<FEditorWidgetsModule>(TEXT("EditorWidgets"));
56 Объявляет — IDetailCategoryBuilder& VideoPlayerCategory = DetailLayout.EditCategory(TEXT("VideoPlayer"));
57 Операция — VideoPlayerCategory.AddCustomRow(FText::FromString(TEXT("Video Controls"))).WholeRowContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(10.f, 0.f, 0.f, 0.f) .AutoWidth() [ EditorWidgetsModule.CreateTransportControl(TransportControlArgs) ] + SHorizontalBox::Slot() .Padding(10.f, 0.f, 4.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SNumericEntryBox<float>) .AllowSpin(false) .MinValue(0.f) .MaxValue(this, &FCommonVideoPlayerCustomization::GetMaxPlaybackTimeValue) .Value(this, &FCommonVideoPlayerCustomization::GetPlaybackTimeValue) .OnValueCommitted(this, &FCommonVideoPlayerCustomization::HandlePlaybackTimeCommitted) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FCommonVideoPlayerCustomization::GetMaxPlaybackTimeText) ] ] ]
```

<a id="sym-601231"></a>

## FCommonVideoPlayerCustomization::HandlePlayClicked

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 95 · function

```
FReply FCommonVideoPlayerCustomization::HandlePlayClicked()
```

AST · строки 95–107

```
97 Если (VideoPlayer->IsPlaying() && VideoPlayer->GetPlaybackRate() > 0.f)
99   Вызывает VideoPlayer->Pause()
101 Иначе
103   Вызывает VideoPlayer->Play()
106 Возвращает FReply::Handled()
```

<a id="sym-601232"></a>

## FCommonVideoPlayerCustomization::HandleGoToStartClicked

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 109 · function

```
FReply FCommonVideoPlayerCustomization::HandleGoToStartClicked()
```

AST · строки 109–113

```
111 Вызывает VideoPlayer->Seek(0.f)
112 Возвращает FReply::Handled()
```

<a id="sym-601233"></a>

## FCommonVideoPlayerCustomization::HandleBackwardStep

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 115 · function

```
FReply FCommonVideoPlayerCustomization::HandleBackwardStep()
```

AST · строки 115–119

```
117 Вызывает VideoPlayer->Seek(VideoPlayer->GetPlaybackTime() - VideoPlayerPreviewStepSize)
118 Возвращает FReply::Handled()
```

<a id="sym-601234"></a>

## FCommonVideoPlayerCustomization::HandleForwardStep

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 121 · function

```
FReply FCommonVideoPlayerCustomization::HandleForwardStep()
```

AST · строки 121–125

```
123 Вызывает VideoPlayer->Seek(VideoPlayer->GetPlaybackTime() + VideoPlayerPreviewStepSize)
124 Возвращает FReply::Handled()
```

<a id="sym-601235"></a>

## FCommonVideoPlayerCustomization::HandleGoToEndClicked

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 127 · function

```
FReply FCommonVideoPlayerCustomization::HandleGoToEndClicked()
```

AST · строки 127–131

```
129 Вызывает VideoPlayer->Seek(VideoPlayer->GetVideoDuration())
130 Возвращает FReply::Handled()
```

<a id="sym-601236"></a>

## FCommonVideoPlayerCustomization::HandlePauseClicked

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 133 · function

```
FReply FCommonVideoPlayerCustomization::HandlePauseClicked()
```

AST · строки 133–137

```
135 Вызывает VideoPlayer->Pause()
136 Возвращает FReply::Handled()
```

<a id="sym-601237"></a>

## FCommonVideoPlayerCustomization::HandleReverseClicked

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 139 · function

```
FReply FCommonVideoPlayerCustomization::HandleReverseClicked()
```

AST · строки 139–151

```
141 Если (VideoPlayer->IsPlaying() && VideoPlayer->GetPlaybackRate() < 0.f)
143   Вызывает VideoPlayer->Pause()
145 Иначе
147   Вызывает VideoPlayer->Reverse()
150 Возвращает FReply::Handled()
```

<a id="sym-601238"></a>

## FCommonVideoPlayerCustomization::GetPlaybackMode

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 153 · function

```
EPlaybackMode::Type FCommonVideoPlayerCustomization::GetPlaybackMode() const
```

AST · строки 153–160

```
155 Если (VideoPlayer->IsPlaying())
157   Возвращает VideoPlayer->GetPlaybackRate() > 0.f ? EPlaybackMode::PlayingForward : EPlaybackMode::PlayingReverse
159 Возвращает EPlaybackMode::Stopped
```

<a id="sym-601239"></a>

## FCommonVideoPlayerCustomization::GetMaxPlaybackTimeValue

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 162 · function

```
TOptional<float> FCommonVideoPlayerCustomization::GetMaxPlaybackTimeValue() const
```

Возвращает результат VideoPlayer->GetVideoDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает VideoPlayer->GetVideoDuration()
```

<a id="sym-601240"></a>

## FCommonVideoPlayerCustomization::GetPlaybackTimeValue

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 167 · function

```
TOptional<float> FCommonVideoPlayerCustomization::GetPlaybackTimeValue() const
```

Возвращает результат VideoPlayer->GetPlaybackTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает VideoPlayer->GetPlaybackTime()
```

<a id="sym-601241"></a>

## FCommonVideoPlayerCustomization::HandlePlaybackTimeCommitted

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 172 · function

```
void FCommonVideoPlayerCustomization::HandlePlaybackTimeCommitted(float NewTime,ETextCommit::Type)
```

AST · строки 172–177

```
174 Вызывает VideoPlayer->Seek(NewTime)
175 Вызывает VideoPlayer->Pause()
176 Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Mouse)
```

<a id="sym-601242"></a>

## FCommonVideoPlayerCustomization::GetMaxPlaybackTimeText

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 179 · function

```
FText FCommonVideoPlayerCustomization::GetMaxPlaybackTimeText() const
```

AST · строки 179–182

```
181 Возвращает FText::FromString(FString::Printf(TEXT(" / %.1f"), VideoPlayer->GetVideoDuration()))
```

<a id="sym-601243"></a>

## FCommonVideoPlayerCustomization::HandleCreateMuteToggleWidget

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 184 · function

```
TSharedRef<SWidget> FCommonVideoPlayerCustomization::HandleCreateMuteToggleWidget() const
```

AST · строки 184–195

```
186 Возвращает SNew(SButton) .OnClicked(this, &FCommonVideoPlayerCustomization::HandleToggleMuteClicked) .ButtonStyle(FAppStyle::Get(), TEXT("NoBorder")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &FCommonVideoPlayerCustomization::GetMuteToggleIcon) ]
```

<a id="sym-601244"></a>

## FCommonVideoPlayerCustomization::GetMuteToggleIcon

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 197 · function

```
const FSlateBrush * FCommonVideoPlayerCustomization::GetMuteToggleIcon() const
```

AST · строки 197–201

```
199 Объявляет — static const FVolumeControlStyle VolumeStyle = FAppStyle::GetWidgetStyle<FVolumeControlStyle>(TEXT("VolumeControl"));
200 Возвращает VideoPlayer->IsMuted() ? &VolumeStyle.MutedImage : &VolumeStyle.HighVolumeImage
```

<a id="sym-601245"></a>

## FCommonVideoPlayerCustomization::HandleToggleMuteClicked

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.cpp, строка 203 · function

```
FReply FCommonVideoPlayerCustomization::HandleToggleMuteClicked() const
```

AST · строки 203–207

```
205 Вызывает VideoPlayer->SetIsMuted(!VideoPlayer->IsMuted())
206 Возвращает FReply::Handled()
```

<a id="sym-601246"></a>

## FCommonVideoPlayerCustomization::MakeInstance

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FCommonVideoPlayerCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0602.md#sym-601229)

<a id="sym-601247"></a>

## FCommonVideoPlayerCustomization::CustomizeDetails

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 18 · prototype

```
void FCommonVideoPlayerCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0602.md#sym-601230)

<a id="sym-601248"></a>

## FCommonVideoPlayerCustomization::HandlePlayClicked

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 21 · prototype

```
FReply FCommonVideoPlayerCustomization::HandlePlayClicked()
```

[Разбор связанной реализации](symbols-0602.md#sym-601231)

<a id="sym-601249"></a>

## FCommonVideoPlayerCustomization::HandleGoToStartClicked

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 22 · prototype

```
FReply FCommonVideoPlayerCustomization::HandleGoToStartClicked()
```

[Разбор связанной реализации](symbols-0602.md#sym-601232)

<a id="sym-601250"></a>

## FCommonVideoPlayerCustomization::HandleBackwardStep

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 23 · prototype

```
FReply FCommonVideoPlayerCustomization::HandleBackwardStep()
```

[Разбор связанной реализации](symbols-0602.md#sym-601233)

<a id="sym-601251"></a>

## FCommonVideoPlayerCustomization::HandleForwardStep

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 24 · prototype

```
FReply FCommonVideoPlayerCustomization::HandleForwardStep()
```

[Разбор связанной реализации](symbols-0602.md#sym-601234)

<a id="sym-601252"></a>

## FCommonVideoPlayerCustomization::HandleGoToEndClicked

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 25 · prototype

```
FReply FCommonVideoPlayerCustomization::HandleGoToEndClicked()
```

[Разбор связанной реализации](symbols-0602.md#sym-601235)

<a id="sym-601253"></a>

## FCommonVideoPlayerCustomization::HandlePauseClicked

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 26 · prototype

```
FReply FCommonVideoPlayerCustomization::HandlePauseClicked()
```

[Разбор связанной реализации](symbols-0602.md#sym-601236)

<a id="sym-601254"></a>

## FCommonVideoPlayerCustomization::HandleReverseClicked

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 27 · prototype

```
FReply FCommonVideoPlayerCustomization::HandleReverseClicked()
```

[Разбор связанной реализации](symbols-0602.md#sym-601237)

<a id="sym-601255"></a>

## FCommonVideoPlayerCustomization::GetPlaybackMode

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 28 · prototype

```
EPlaybackMode::Type FCommonVideoPlayerCustomization::GetPlaybackMode() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601238)

<a id="sym-601256"></a>

## FCommonVideoPlayerCustomization::GetMaxPlaybackTimeValue

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 30 · prototype

```
TOptional<float> FCommonVideoPlayerCustomization::GetMaxPlaybackTimeValue() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601239)

<a id="sym-601257"></a>

## FCommonVideoPlayerCustomization::GetPlaybackTimeValue

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 31 · prototype

```
TOptional<float> FCommonVideoPlayerCustomization::GetPlaybackTimeValue() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601240)

<a id="sym-601258"></a>

## FCommonVideoPlayerCustomization::HandlePlaybackTimeCommitted

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 32 · prototype

```
void FCommonVideoPlayerCustomization::HandlePlaybackTimeCommitted(float NewTime,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-0602.md#sym-601241)

<a id="sym-601259"></a>

## FCommonVideoPlayerCustomization::GetMaxPlaybackTimeText

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 33 · prototype

```
FText FCommonVideoPlayerCustomization::GetMaxPlaybackTimeText() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601242)

<a id="sym-601260"></a>

## FCommonVideoPlayerCustomization::HandleCreateMuteToggleWidget

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 35 · prototype

```
TSharedRef<SWidget> FCommonVideoPlayerCustomization::HandleCreateMuteToggleWidget() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601243)

<a id="sym-601261"></a>

## FCommonVideoPlayerCustomization::GetMuteToggleIcon

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 36 · prototype

```
const FSlateBrush * FCommonVideoPlayerCustomization::GetMuteToggleIcon() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601244)

<a id="sym-601262"></a>

## FCommonVideoPlayerCustomization::HandleToggleMuteClicked

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Private/CommonVideoPlayerCustomization.h, строка 37 · prototype

```
FReply FCommonVideoPlayerCustomization::HandleToggleMuteClicked() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601245)

<a id="sym-601263"></a>

## UCommonGenericInputActionDataTableFactory::FactoryCreateNew

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Public/CommonGenericInputActionDataTableFactory.h, строка 14 · prototype

```
UObject * UCommonGenericInputActionDataTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0602.md#sym-601225)

Комментарий исходника

```
UFactory interface
```

<a id="sym-601264"></a>

## FCommonUIEditorModule::StartupModule

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Public/CommonUIEditorModule.h, строка 11 · prototype

```
void FCommonUIEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0602.md#sym-601227)

<a id="sym-601265"></a>

## FCommonUIEditorModule::ShutdownModule

Plugins/Runtime/CommonUI/Source/CommonUIEditor/Public/CommonUIEditorModule.h, строка 12 · prototype

```
void FCommonUIEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0602.md#sym-601228)

<a id="sym-601266"></a>

## ReadRawBuffer

Plugins/Runtime/ComputeFramework/Shaders/Private/BufferAlias.ush, строка 9 · function

```
void ReadRawBuffer(in StructuredBuffer<float> InBuffer,in uint InBufferIndex,out float3 OutValue)
```

AST · строки 9–14

```
11 Записывает в OutValue.x значение InBuffer[InBufferIndex * 3 + 0]
12 Записывает в OutValue.y значение InBuffer[InBufferIndex * 3 + 1]
13 Записывает в OutValue.z значение InBuffer[InBufferIndex * 3 + 2]
```

<a id="sym-601267"></a>

## ReadRawBuffer

Plugins/Runtime/ComputeFramework/Shaders/Private/BufferAlias.ush, строка 15 · function

```
void ReadRawBuffer(in RWStructuredBuffer<float> InBuffer,in uint InBufferIndex,out float3 OutValue)
```

AST · строки 15–20

```
17 Записывает в OutValue.x значение InBuffer[InBufferIndex * 3 + 0]
18 Записывает в OutValue.y значение InBuffer[InBufferIndex * 3 + 1]
19 Записывает в OutValue.z значение InBuffer[InBufferIndex * 3 + 2]
```

<a id="sym-601268"></a>

## WriteRawBuffer

Plugins/Runtime/ComputeFramework/Shaders/Private/BufferAlias.ush, строка 21 · function

```
void WriteRawBuffer(in RWStructuredBuffer<float> InBuffer,in uint InBufferIndex,in float3 InValue)
```

AST · строки 21–26

```
23 Записывает в InBuffer[InBufferIndex * 3 + 0] значение InValue.x
24 Записывает в InBuffer[InBufferIndex * 3 + 1] значение InValue.y
25 Записывает в InBuffer[InBufferIndex * 3 + 2] значение InValue.z
```

<a id="sym-601269"></a>

## ReadRawBuffer

Plugins/Runtime/ComputeFramework/Shaders/Private/BufferAlias.ush, строка 28 · function

```
void ReadRawBuffer(in StructuredBuffer<int> InBuffer,in uint InBufferIndex,out int3 OutValue)
```

AST · строки 28–33

```
30 Записывает в OutValue.x значение InBuffer[InBufferIndex * 3 + 0]
31 Записывает в OutValue.y значение InBuffer[InBufferIndex * 3 + 1]
32 Записывает в OutValue.z значение InBuffer[InBufferIndex * 3 + 2]
```

<a id="sym-601270"></a>

## ReadRawBuffer

Plugins/Runtime/ComputeFramework/Shaders/Private/BufferAlias.ush, строка 34 · function

```
void ReadRawBuffer(in RWStructuredBuffer<int> InBuffer,in uint InBufferIndex,out int3 OutValue)
```

AST · строки 34–39

```
36 Записывает в OutValue.x значение InBuffer[InBufferIndex * 3 + 0]
37 Записывает в OutValue.y значение InBuffer[InBufferIndex * 3 + 1]
38 Записывает в OutValue.z значение InBuffer[InBufferIndex * 3 + 2]
```

<a id="sym-601271"></a>

## WriteRawBuffer

Plugins/Runtime/ComputeFramework/Shaders/Private/BufferAlias.ush, строка 40 · function

```
void WriteRawBuffer(in RWStructuredBuffer<int> InBuffer,in uint InBufferIndex,in int3 InValue)
```

AST · строки 40–45

```
42 Записывает в InBuffer[InBufferIndex * 3 + 0] значение InValue.x
43 Записывает в InBuffer[InBufferIndex * 3 + 1] значение InValue.y
44 Записывает в InBuffer[InBufferIndex * 3 + 2] значение InValue.z
```

<a id="sym-601272"></a>

## Store

Plugins/Runtime/ComputeFramework/Shaders/Private/ComputeDataInterfaceBuffer.ush, строка 51 · prototype

```
_BufferUAV. Store(Index * VALUE_TYPE_STRIDE_BYTES,Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-601273"></a>

## Store2

Plugins/Runtime/ComputeFramework/Shaders/Private/ComputeDataInterfaceBuffer.ush, строка 55 · prototype

```
_BufferUAV. Store2(Index * VALUE_TYPE_STRIDE_BYTES,Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-601274"></a>

## Store3

Plugins/Runtime/ComputeFramework/Shaders/Private/ComputeDataInterfaceBuffer.ush, строка 59 · prototype

```
_BufferUAV. Store3(Index * VALUE_TYPE_STRIDE_BYTES,Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-601275"></a>

## Store4

Plugins/Runtime/ComputeFramework/Shaders/Private/ComputeDataInterfaceBuffer.ush, строка 63 · prototype

```
_BufferUAV. Store4(Index * VALUE_TYPE_STRIDE_BYTES,Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-601276"></a>

## Store

Plugins/Runtime/ComputeFramework/Shaders/Private/ComputeDataInterfaceBuffer.ush, строка 100 · prototype

```
_BufferUAV. Store(Index * VALUE_TYPE_STRIDE_BYTES,asuint (Value))
```

Реализация для этой записи пока не установлена.

<a id="sym-601277"></a>

## Store2

Plugins/Runtime/ComputeFramework/Shaders/Private/ComputeDataInterfaceBuffer.ush, строка 104 · prototype

```
_BufferUAV. Store2(Index * VALUE_TYPE_STRIDE_BYTES,asuint (Value))
```

Реализация для этой записи пока не установлена.

<a id="sym-601278"></a>

## Store3

Plugins/Runtime/ComputeFramework/Shaders/Private/ComputeDataInterfaceBuffer.ush, строка 108 · prototype

```
_BufferUAV. Store3(Index * VALUE_TYPE_STRIDE_BYTES,asuint (Value))
```

Реализация для этой записи пока не установлена.

<a id="sym-601279"></a>

## Store4

Plugins/Runtime/ComputeFramework/Shaders/Private/ComputeDataInterfaceBuffer.ush, строка 112 · prototype

```
_BufferUAV. Store4(Index * VALUE_TYPE_STRIDE_BYTES,asuint (Value))
```

Реализация для этой записи пока не установлена.

<a id="sym-601280"></a>

## Store

Plugins/Runtime/ComputeFramework/Shaders/Private/ComputeDataInterfaceBuffer.ush, строка 149 · prototype

```
_BufferUAV. Store(Index * VALUE_TYPE_STRIDE_BYTES,asuint (Value))
```

Реализация для этой записи пока не установлена.

<a id="sym-601281"></a>

## Store2

Plugins/Runtime/ComputeFramework/Shaders/Private/ComputeDataInterfaceBuffer.ush, строка 153 · prototype

```
_BufferUAV. Store2(Index * VALUE_TYPE_STRIDE_BYTES,asuint (Value))
```

Реализация для этой записи пока не установлена.

<a id="sym-601282"></a>

## Store3

Plugins/Runtime/ComputeFramework/Shaders/Private/ComputeDataInterfaceBuffer.ush, строка 157 · prototype

```
_BufferUAV. Store3(Index * VALUE_TYPE_STRIDE_BYTES,asuint (Value))
```

Реализация для этой записи пока не установлена.

<a id="sym-601283"></a>

## Store4

Plugins/Runtime/ComputeFramework/Shaders/Private/ComputeDataInterfaceBuffer.ush, строка 161 · prototype

```
_BufferUAV. Store4(Index * VALUE_TYPE_STRIDE_BYTES,asuint (Value))
```

Реализация для этой записи пока не установлена.

<a id="sym-601284"></a>

## InterlockedAdd

Plugins/Runtime/ComputeFramework/Shaders/Private/ComputeDataInterfaceBuffer.ush, строка 196 · prototype

```
_BufferUAV. InterlockedAdd(Index * VALUE_TYPE_STRIDE_BYTES,Value,OldValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-601285"></a>

## InterlockedMin

Plugins/Runtime/ComputeFramework/Shaders/Private/ComputeDataInterfaceBuffer.ush, строка 206 · prototype

```
_BufferUAV. InterlockedMin(Index * VALUE_TYPE_STRIDE_BYTES,Value,OldValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-601286"></a>

## InterlockedMax

Plugins/Runtime/ComputeFramework/Shaders/Private/ComputeDataInterfaceBuffer.ush, строка 216 · prototype

```
_BufferUAV. InterlockedMax(Index * VALUE_TYPE_STRIDE_BYTES,Value,OldValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-601287"></a>

## UComputeDataInterfaceBuffer::GetClassName

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceBuffer.h, строка 37 · function

```
TCHAR const * UComputeDataInterfaceBuffer::GetClassName() const
```

Возвращает результат TEXT с аргументами "Buffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TEXT("Buffer")
```

<a id="sym-601288"></a>

## UComputeDataInterfaceBuffer::GetSupportedInputs

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceBuffer.h, строка 38 · prototype

```
void UComputeDataInterfaceBuffer::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601317)

<a id="sym-601289"></a>

## UComputeDataInterfaceBuffer::GetSupportedOutputs

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceBuffer.h, строка 39 · prototype

```
void UComputeDataInterfaceBuffer::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601318)

<a id="sym-601290"></a>

## UComputeDataInterfaceBuffer::GetShaderParameters

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceBuffer.h, строка 40 · prototype

```
void UComputeDataInterfaceBuffer::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-601291"></a>

## UComputeDataInterfaceBuffer::GetShaderVirtualPath

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceBuffer.h, строка 41 · prototype

```
TCHAR const * UComputeDataInterfaceBuffer::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601320)

<a id="sym-601292"></a>

## UComputeDataInterfaceBuffer::GetShaderHash

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceBuffer.h, строка 42 · prototype

```
void UComputeDataInterfaceBuffer::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601321)

<a id="sym-601293"></a>

## UComputeDataInterfaceBuffer::GetHLSL

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceBuffer.h, строка 43 · prototype

```
void UComputeDataInterfaceBuffer::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601322)

<a id="sym-601294"></a>

## UComputeDataInterfaceBuffer::CreateDataProvider

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceBuffer.h, строка 44 · prototype

```
UComputeDataProvider * UComputeDataInterfaceBuffer::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601323)

<a id="sym-601295"></a>

## UBufferDataProvider::Initialize

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceBuffer.h, строка 67 · prototype

```
void UBufferDataProvider::Initialize(int32 InDataInterfaceIndex,UComputeDataInterface const * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0602.md#sym-601324)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-601296"></a>

## UBufferDataProvider::GetRenderProxy

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceBuffer.h, строка 68 · prototype

```
FComputeDataProviderRenderProxy * UBufferDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0602.md#sym-601325)

<a id="sym-601297"></a>

## FBufferDataProviderProxy::IsValid

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceBuffer.h, строка 89 · prototype

```
bool FBufferDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601327)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-601298"></a>

## FBufferDataProviderProxy::AllocateResources

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceBuffer.h, строка 90 · prototype

```
void FBufferDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0602.md#sym-601328)

<a id="sym-601299"></a>

## FBufferDataProviderProxy::GatherDispatchData

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceBuffer.h, строка 91 · prototype

```
void FBufferDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0602.md#sym-601329)

<a id="sym-601300"></a>

## FBufferDataProviderProxy::FBufferDataProviderProxy

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceBuffer.h, строка 95 · prototype

```
FBufferDataProviderProxy::FBufferDataProviderProxy(uint32 InElementStride,uint32 InElementCount,bool bInClearBeforeUse)
```

[Разбор связанной реализации](symbols-0602.md#sym-601326)

<a id="sym-601301"></a>

## UComputeDataInterfaceDispatch::GetClassName

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceDispatch.h, строка 19 · function

```
TCHAR const * UComputeDataInterfaceDispatch::GetClassName() const
```

Возвращает результат TEXT с аргументами "Dispatch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("Dispatch")
```

<a id="sym-601302"></a>

## UComputeDataInterfaceDispatch::IsExecutionInterface

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceDispatch.h, строка 20 · function

```
bool UComputeDataInterfaceDispatch::IsExecutionInterface() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-601303"></a>

## UComputeDataInterfaceDispatch::GetSupportedInputs

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceDispatch.h, строка 21 · prototype

```
void UComputeDataInterfaceDispatch::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601330)

<a id="sym-601304"></a>

## UComputeDataInterfaceDispatch::GetShaderParameters

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceDispatch.h, строка 22 · prototype

```
void UComputeDataInterfaceDispatch::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-601305"></a>

## UComputeDataInterfaceDispatch::GetShaderVirtualPath

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceDispatch.h, строка 23 · prototype

```
const TCHAR * UComputeDataInterfaceDispatch::GetShaderVirtualPath() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601332)

<a id="sym-601306"></a>

## UComputeDataInterfaceDispatch::GetShaderHash

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceDispatch.h, строка 24 · prototype

```
void UComputeDataInterfaceDispatch::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601333)

<a id="sym-601307"></a>

## UComputeDataInterfaceDispatch::GetHLSL

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceDispatch.h, строка 25 · prototype

```
void UComputeDataInterfaceDispatch::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601334)

<a id="sym-601308"></a>

## UComputeDataInterfaceDispatch::CreateDataProvider

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceDispatch.h, строка 26 · prototype

```
UComputeDataProvider * UComputeDataInterfaceDispatch::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601335)

<a id="sym-601309"></a>

## UDispatchDataProvider::Initialize

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceDispatch.h, строка 40 · prototype

```
void UDispatchDataProvider::Initialize(int32 InDataInterfaceIndex,UComputeDataInterface const * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0602.md#sym-601336)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-601310"></a>

## UDispatchDataProvider::GetRenderProxy

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceDispatch.h, строка 41 · prototype

```
FComputeDataProviderRenderProxy * UDispatchDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0602.md#sym-601337)

<a id="sym-601311"></a>

## FDispatchDataProviderProxy::IsValid

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceDispatch.h, строка 53 · prototype

```
bool FDispatchDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601339)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-601312"></a>

## FDispatchDataProviderProxy::GetDispatchThreadCount

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceDispatch.h, строка 54 · prototype

```
int32 FDispatchDataProviderProxy::GetDispatchThreadCount(TArray<FIntVector> & InOutThreadCounts) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601340)

<a id="sym-601313"></a>

## FDispatchDataProviderProxy::GatherDispatchData

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceDispatch.h, строка 55 · prototype

```
void FDispatchDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0602.md#sym-601341)

<a id="sym-601314"></a>

## FDispatchDataProviderProxy::FDispatchDataProviderProxy

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Internal/ComputeFramework/ComputeDataInterfaceDispatch.h, строка 59 · prototype

```
FDispatchDataProviderProxy::FDispatchDataProviderProxy(FIntVector InThreadCount)
```

[Разбор связанной реализации](symbols-0602.md#sym-601338)

<a id="sym-601315"></a>

## GetValueTypeFromEnum

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceBuffer.cpp, строка 14 · function

```
FShaderValueTypeHandle GetValueTypeFromEnum(EComputeDataInterfaceBufferType InEnumValueType)
```

AST · строки 14–32

```
16 Выбор ветви — switch (InEnumValueType)
18   Ветка EComputeDataInterfaceBufferType::Uint
18     Возвращает FShaderValueType::Get(EShaderFundamentalType::Uint)
19   Ветка EComputeDataInterfaceBufferType::Float
19     Возвращает FShaderValueType::Get(EShaderFundamentalType::Float)
20   Ветка EComputeDataInterfaceBufferType::Int2
20     Возвращает FShaderValueType::Get(EShaderFundamentalType::Int, 2)
21   Ветка EComputeDataInterfaceBufferType::Uint2
21     Возвращает FShaderValueType::Get(EShaderFundamentalType::Uint, 2)
22   Ветка EComputeDataInterfaceBufferType::Float2
22     Возвращает FShaderValueType::Get(EShaderFundamentalType::Float, 2)
23   Ветка EComputeDataInterfaceBufferType::Int3
23     Возвращает FShaderValueType::Get(EShaderFundamentalType::Int, 3)
24   Ветка EComputeDataInterfaceBufferType::Uint3
24     Возвращает FShaderValueType::Get(EShaderFundamentalType::Uint, 3)
25   Ветка EComputeDataInterfaceBufferType::Float3
25     Возвращает FShaderValueType::Get(EShaderFundamentalType::Float, 3)
26   Ветка EComputeDataInterfaceBufferType::Int4
26     Возвращает FShaderValueType::Get(EShaderFundamentalType::Int, 4)
27   Ветка EComputeDataInterfaceBufferType::Uint4
27     Возвращает FShaderValueType::Get(EShaderFundamentalType::Uint, 4)
28   Ветка EComputeDataInterfaceBufferType::Float4
28     Возвращает FShaderValueType::Get(EShaderFundamentalType::Float, 4)
29   Ветка EComputeDataInterfaceBufferType::Int
30   Ветка default
30     Возвращает FShaderValueType::Get(EShaderFundamentalType::Int)
```

<a id="sym-601316"></a>

## SupportsAtomics

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceBuffer.cpp, строка 34 · function

```
bool SupportsAtomics(FShaderValueTypeHandle InValueType)
```

AST · строки 34–37

```
36 Возвращает (InValueType->DimensionType == EShaderFundamentalDimensionType::Scalar && (InValueType->Type == EShaderFundamentalType::Int || InValueType->Type == EShaderFundamentalType::Uint))
```

<a id="sym-601317"></a>

## UComputeDataInterfaceBuffer::GetSupportedInputs

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceBuffer.cpp, строка 39 · function

```
void UComputeDataInterfaceBuffer::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 39–54

```
41 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumValues")) .AddReturnType(EShaderFundamentalType::Uint)
45 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValue")) .AddReturnType(GetValueTypeFromEnum(ValueType)) .AddParam(EShaderFundamentalType::Uint)
50 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadValueUAV")) .AddReturnType(GetValueTypeFromEnum(ValueType)) .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-601318"></a>

## UComputeDataInterfaceBuffer::GetSupportedOutputs

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceBuffer.cpp, строка 56 · function

```
void UComputeDataInterfaceBuffer::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 56–80

```
58 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WriteValue")) .AddParam(EShaderFundamentalType::Uint) .AddParam(GetValueTypeFromEnum(ValueType))
63 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WriteAtomicAdd")) .AddReturnType(GetValueTypeFromEnum(ValueType)) .AddParam(EShaderFundamentalType::Uint) .AddParam(GetValueTypeFromEnum(ValueType))
69 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WriteAtomicMin")) .AddReturnType(GetValueTypeFromEnum(ValueType)) .AddParam(EShaderFundamentalType::Uint) .AddParam(GetValueTypeFromEnum(ValueType))
75 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WriteAtomicMax")) .AddReturnType(GetValueTypeFromEnum(ValueType)) .AddParam(EShaderFundamentalType::Uint) .AddParam(GetValueTypeFromEnum(ValueType))
```

<a id="sym-601319"></a>

## SHADER_PARAMETER

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceBuffer.cpp, строка 83 · function

```
FBufferDataInterfaceParameters, SHADER_PARAMETER(uint32,BufferElementCount)
```

Границы Ctags · строки 83–91

```
90 Вызывает InOutBuilder.AddNestedStruct<FBufferDataInterfaceParameters>(UID)
```

<a id="sym-601320"></a>

## UComputeDataInterfaceBuffer::GetShaderVirtualPath

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceBuffer.cpp, строка 95 · function

```
TCHAR const * UComputeDataInterfaceBuffer::GetShaderVirtualPath() const
```

AST · строки 95–98

```
97 Возвращает TemplateFilePath
```

<a id="sym-601321"></a>

## UComputeDataInterfaceBuffer::GetShaderHash

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceBuffer.cpp, строка 100 · function

```
void UComputeDataInterfaceBuffer::GetShaderHash(FString & InOutKey) const
```

AST · строки 100–103

```
102 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-601322"></a>

## UComputeDataInterfaceBuffer::GetHLSL

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceBuffer.cpp, строка 105 · function

```
void UComputeDataInterfaceBuffer::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 105–123

```
107 Объявляет — const FString ValueTypeName = GetValueTypeFromEnum(ValueType)->ToString();
108 Объявляет — const int32 ValueTypeStride = GetValueTypeFromEnum(ValueType)->GetResourceElementSize();
109 Объявляет — const bool bSupportAtomic = SupportsAtomics(GetValueTypeFromEnum(ValueType));
111 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, { TEXT("ValueType"), ValueTypeName }, { TEXT("ValueTypeStride"), ValueTypeStride }, { TEXT("SupportAtomic"), bSupportAtomic ? 1 : 0 }, { TEXT("SplitReadWrite"), bAllowReadWrite ? 0 : 1 }, };
120 Объявляет — FString TemplateFile;
121 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
122 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-601323"></a>

## UComputeDataInterfaceBuffer::CreateDataProvider

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceBuffer.cpp, строка 125 · function

```
UComputeDataProvider * UComputeDataInterfaceBuffer::CreateDataProvider() const
```

AST · строки 125–130

```
127 Объявляет — UBufferDataProvider* Provider = NewObject<UBufferDataProvider>();
128 Записывает в Provider->ValueType значение ValueType
129 Возвращает Provider
```

<a id="sym-601324"></a>

## UBufferDataProvider::Initialize

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceBuffer.cpp, строка 132 · function

```
void UBufferDataProvider::Initialize(int32 InDataInterfaceIndex,UComputeDataInterface const * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 132–144

```
134 Если (UComputeGraphComponent* BindingComponent = Cast<UComputeGraphComponent>(InBinding))
136   Вызывает BindingComponent->InitializeProvider(InDataInterfaceIndex, this)
140 Если (InInputMask != 0 && InOutputMask == 0)
142   Записывает в bClearBeforeUse значение true
```

<a id="sym-601325"></a>

## UBufferDataProvider::GetRenderProxy

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceBuffer.cpp, строка 146 · function

```
FComputeDataProviderRenderProxy * UBufferDataProvider::GetRenderProxy()
```

AST · строки 146–150

```
148 Объявляет — const uint32 ElementStride = GetValueTypeFromEnum(ValueType)->GetResourceElementSize();
149 Возвращает new FBufferDataProviderProxy(ElementStride, (uint32)FMath::Max(ElementCount, 0), bClearBeforeUse)
```

<a id="sym-601326"></a>

## FBufferDataProviderProxy::FBufferDataProviderProxy

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceBuffer.cpp, строка 152 · function

```
FBufferDataProviderProxy::FBufferDataProviderProxy(uint32 InElementStride,uint32 InElementCount,bool bInClearBeforeUse)
```

AST · строки 152–157

```
153 Инициализирует — : ElementStride(InElementStride) , ElementCount(InElementCount) , bClearBeforeUse(bInClearBeforeUse)
156 Пустое тело функции.
```

<a id="sym-601327"></a>

## FBufferDataProviderProxy::IsValid

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceBuffer.cpp, строка 159 · function

```
bool FBufferDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 159–177

```
161 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
163   Возвращает false
166 Если (ElementStride % 4 != 0)
168   Возвращает false
171 Если (ElementCount == 0)
173   Возвращает false
176 Возвращает true
```

<a id="sym-601328"></a>

## FBufferDataProviderProxy::AllocateResources

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceBuffer.cpp, строка 179 · function

```
void FBufferDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 179–189

```
181 Записывает в Buffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateByteAddressDesc(ElementStride * ElementCount), TEXT("ComputeFrameworkBuffer"), ERDGBufferFlags::None)
182 Записывает в BufferSRV значение GraphBuilder.CreateSRV(Buffer)
183 Записывает в BufferUAV значение GraphBuilder.CreateUAV(Buffer, ERDGUnorderedAccessViewFlags::SkipBarrier)
185 Если (bClearBeforeUse)
187   Вызывает AddClearUAVPass(GraphBuilder, BufferUAV, 0)
```

<a id="sym-601329"></a>

## FBufferDataProviderProxy::GatherDispatchData

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceBuffer.cpp, строка 191 · function

```
void FBufferDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 191–201

```
193 Объявляет — TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
194 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
196   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
197   Записывает в Parameters.BufferElementCount значение ElementCount
198   Записывает в Parameters.BufferSRV значение BufferSRV
199   Записывает в Parameters.BufferUAV значение BufferUAV
```

<a id="sym-601330"></a>

## UComputeDataInterfaceDispatch::GetSupportedInputs

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceDispatch.cpp, строка 13 · function

```
void UComputeDataInterfaceDispatch::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 13–18

```
15 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumThreads")) .AddReturnType(FShaderValueType::Get(EShaderFundamentalType::Uint, 3))
```

<a id="sym-601331"></a>

## SHADER_PARAMETER

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceDispatch.cpp, строка 21 · function

```
FDataInterfaceDispatchParameters, SHADER_PARAMETER(FUintVector3,NumThreads)
```

Границы Ctags · строки 21–27

```
26 Вызывает InOutBuilder.AddNestedStruct<FDataInterfaceDispatchParameters>(UID)
```

<a id="sym-601332"></a>

## UComputeDataInterfaceDispatch::GetShaderVirtualPath

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceDispatch.cpp, строка 31 · function

```
const TCHAR * UComputeDataInterfaceDispatch::GetShaderVirtualPath() const
```

AST · строки 31–34

```
33 Возвращает TemplateFilePath
```

<a id="sym-601333"></a>

## UComputeDataInterfaceDispatch::GetShaderHash

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceDispatch.cpp, строка 36 · function

```
void UComputeDataInterfaceDispatch::GetShaderHash(FString & InOutKey) const
```

AST · строки 36–39

```
38 Вызывает GetShaderFileHash(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-601334"></a>

## UComputeDataInterfaceDispatch::GetHLSL

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceDispatch.cpp, строка 41 · function

```
void UComputeDataInterfaceDispatch::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 41–51

```
43 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
48 Объявляет — FString TemplateFile;
49 Вызывает LoadShaderSourceFile(TemplateFilePath, EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
50 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-601335"></a>

## UComputeDataInterfaceDispatch::CreateDataProvider

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceDispatch.cpp, строка 53 · function

```
UComputeDataProvider * UComputeDataInterfaceDispatch::CreateDataProvider() const
```

AST · строки 53–56

```
55 Возвращает NewObject<UDispatchDataProvider>()
```

<a id="sym-601336"></a>

## UDispatchDataProvider::Initialize

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceDispatch.cpp, строка 58 · function

```
void UDispatchDataProvider::Initialize(int32 InDataInterfaceIndex,UComputeDataInterface const * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 58–64

```
60 Если (UComputeGraphComponent* BindingComponent = Cast<UComputeGraphComponent>(InBinding))
62   Вызывает BindingComponent->InitializeProvider(InDataInterfaceIndex, this)
```

<a id="sym-601337"></a>

## UDispatchDataProvider::GetRenderProxy

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceDispatch.cpp, строка 66 · function

```
FComputeDataProviderRenderProxy * UDispatchDataProvider::GetRenderProxy()
```

AST · строки 66–70

```
68 Объявляет — FDispatchDataProviderProxy* Proxy = new FDispatchDataProviderProxy(ThreadCount);
69 Возвращает Proxy
```

<a id="sym-601338"></a>

## FDispatchDataProviderProxy::FDispatchDataProviderProxy

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceDispatch.cpp, строка 72 · function

```
FDispatchDataProviderProxy::FDispatchDataProviderProxy(FIntVector InThreadCount)
```

AST · строки 72–75

```
73 Инициализирует — : ThreadCount(InThreadCount)
74 Пустое тело функции.
```

<a id="sym-601339"></a>

## FDispatchDataProviderProxy::IsValid

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceDispatch.cpp, строка 77 · function

```
bool FDispatchDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 77–85

```
79 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
81   Возвращает false
84 Возвращает (ThreadCount.X > 0 && ThreadCount.Y > 0 && ThreadCount.Z > 0)
```

<a id="sym-601340"></a>

## FDispatchDataProviderProxy::GetDispatchThreadCount

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceDispatch.cpp, строка 87 · function

```
int32 FDispatchDataProviderProxy::GetDispatchThreadCount(TArray<FIntVector> & InOutThreadCounts) const
```

AST · строки 87–92

```
89 Вызывает InOutThreadCounts.Reset()
90 Вызывает InOutThreadCounts.Add(ThreadCount)
91 Возвращает 1
```

<a id="sym-601341"></a>

## FDispatchDataProviderProxy::GatherDispatchData

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/Private/ComputeDataInterfaceDispatch.cpp, строка 94 · function

```
void FDispatchDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 94–102

```
96 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
97 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
99   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
100   Записывает в Parameters.NumThreads значение FUintVector(ThreadCount.X, ThreadCount.Y, ThreadCount.Z)
```

<a id="sym-601342"></a>

## FComputeDataProviderRenderProxy::PreSubmit

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeDataProvider.cpp, строка 9 · function

```
void FComputeDataProviderRenderProxy::PreSubmit(FRDGBuilder & InGraphBuilder) const
```

AST · строки 9–13

```
11 Объявляет — FComputeContext Context = { .GraphBuilder = InGraphBuilder };
12 Вызывает PreSubmit(Context)
```

<a id="sym-601343"></a>

## FComputeDataProviderRenderProxy::PostSubmit

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeDataProvider.cpp, строка 15 · function

```
void FComputeDataProviderRenderProxy::PostSubmit(FRDGBuilder & InGraphBuilder) const
```

AST · строки 15–19

```
17 Объявляет — FComputeContext Context = { .GraphBuilder = InGraphBuilder };
18 Вызывает PostSubmit(Context)
```

<a id="sym-601344"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogComputeFramework)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-601345"></a>

## ComputeFramework::IsSupported

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework.cpp, строка 42 · function

```
bool ComputeFramework::IsSupported(EShaderPlatform ShaderPlatform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsComputeFramework с аргументами ShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsComputeFramework(ShaderPlatform)
```

<a id="sym-601346"></a>

## ComputeFramework::IsEnabled

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework.cpp, строка 47 · function

```
bool ComputeFramework::IsEnabled()
```

AST · строки 47–50

```
49 Возвращает GComputeFrameworkEnable > 0 && FComputeFrameworkModule::GetComputeSystem() != nullptr
```

<a id="sym-601347"></a>

## ComputeFramework::IsDeferredCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework.cpp, строка 52 · function

```
bool ComputeFramework::IsDeferredCompilation()
```

AST · строки 52–62

```
54 Ветка препроцессора — #if WITH_EDITOR
55   Возвращает GComputeFrameworkDeferredCompilation != 0 && !(IsRunningCommandlet() && IsAllowCommandletRendering()) && !GIsAutomationTesting
59   Ветка препроцессора — #else
60     Возвращает false
```

<a id="sym-601348"></a>

## ComputeFramework::RebuildComputeGraphs

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework.cpp, строка 64 · function

```
void ComputeFramework::RebuildComputeGraphs()
```

AST · строки 64–74

```
66 Ветка препроцессора — #if WITH_EDITOR
67   Вызывает FlushShaderFileCache()
69   Цикл — for (TObjectIterator<UComputeGraph> It; It; ++It)
71     Вызывает It->UpdateResources()
```

<a id="sym-601349"></a>

## ComputeFramework::TickCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework.cpp, строка 76 · function

```
void ComputeFramework::TickCompilation(float DeltaSeconds)
```

AST · строки 76–81

```
78 Ветка препроцессора — #if WITH_EDITOR
79   Вызывает GComputeKernelShaderCompilationManager.Tick(DeltaSeconds)
```

<a id="sym-601350"></a>

## ComputeFramework::FlushWork

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework.cpp, строка 83 · function

```
void ComputeFramework::FlushWork(FSceneInterface const * InScene,FName InExecutionGroupName)
```

AST · строки 83–109

```
85 Объявляет — FComputeFrameworkSystem* ComputeSystem = FComputeFrameworkModule::GetComputeSystem();
86 Объявляет — FComputeGraphTaskWorker* ComputeGraphWorker = ComputeSystem != nullptr ? ComputeSystem->GetComputeWorker(InScene) : nullptr;
87 Если (ComputeGraphWorker)
89   Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope({ &UE::RenderCommandPipe::SkeletalMesh });
91   Вызывает ENQUEUE_RENDER_COMMAND(ComputeFrameworkFlushCommand)( [ComputeGraphWorker, InExecutionGroupName, InScene](FRHICommandListImmediate& RHICmdList) { FRDGBuilder GraphBuilder(RHICmdList); FComputeContext Context { .GraphBuilder = GraphBuilder, .ExecutionGroupName = InExecutionGroupName, .FeatureLevel = GMaxRHIFeatureLevel, .Scene = InScene, }; ComputeGraphWorker->SubmitWork(Context); GraphBuilder.Execute(); })
```

<a id="sym-601351"></a>

## ComputeFramework::FlushWork::__anonb9f27ba30102

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework.cpp, строка 93 · function

```
ComputeFramework::FlushWork::__anonb9f27ba30102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 93–107

```
92 Захват лямбды — [ComputeGraphWorker, InExecutionGroupName, InScene]
94 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
96 Объявляет — FComputeContext Context { .GraphBuilder = GraphBuilder, .ExecutionGroupName = InExecutionGroupName, .FeatureLevel = GMaxRHIFeatureLevel, .Scene = InScene, };
104 Вызывает ComputeGraphWorker->SubmitWork(Context)
106 Вызывает GraphBuilder.Execute()
```

<a id="sym-601352"></a>

## ComputeFramework::AbortWork

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework.cpp, строка 111 · function

```
void ComputeFramework::AbortWork(FSceneInterface const * InScene,UObject * InOwnerPointer)
```

AST · строки 111–123

```
113 Объявляет — FComputeFrameworkSystem* ComputeSystem = FComputeFrameworkModule::GetComputeSystem();
114 Объявляет — FComputeGraphTaskWorker* ComputeGraphWorker = ComputeSystem != nullptr ? ComputeSystem->GetComputeWorker(InScene) : nullptr;
115 Если (ComputeGraphWorker)
117   Вызывает ENQUEUE_RENDER_COMMAND(ComputeFrameworkAbortCommand)( [ComputeGraphWorker, InOwnerPointer](FRHICommandListImmediate& RHICmdList) { ComputeGraphWorker->Abort(InOwnerPointer); })
```

<a id="sym-601353"></a>

## ComputeFramework::AbortWork::__anonb9f27ba30202

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework.cpp, строка 119 · function

```
ComputeFramework::AbortWork::__anonb9f27ba30202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [ComputeGraphWorker, InOwnerPointer]
120 Вызывает ComputeGraphWorker->Abort(InOwnerPointer)
```

<a id="sym-601354"></a>

## FComputeFrameworkModule::StartupModule

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeFrameworkModule.h, строка 14 · prototype

```
void FComputeFrameworkModule::StartupModule()
```

[Разбор связанной реализации](symbols-0602.md#sym-601488)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-601355"></a>

## FComputeFrameworkModule::ShutdownModule

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeFrameworkModule.h, строка 15 · prototype

```
void FComputeFrameworkModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0602.md#sym-601489)

<a id="sym-601356"></a>

## FComputeFrameworkModule::GetComputeSystem

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeFrameworkModule.h, строка 18 · function

```
FComputeFrameworkSystem * FComputeFrameworkModule::GetComputeSystem()
```

AST · строки 18–18

```
18 Возвращает ComputeSystem
```

<a id="sym-601357"></a>

## FComputeGraphTaskWorker::Enqueue

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeGraphWorker.h, строка 26 · prototype

```
void FComputeGraphTaskWorker::Enqueue(FName InExecutionGroupName,FName InOwnerName,uint8 InGraphSortPriority,FComputeGraphRenderProxy const * InGraphRenderProxy,TArray<FComputeDataProviderRenderProxy * > InDataProviderRenderProxies,FSimpleDelegate InFallbackDelegate,bool bInEnableRenderCaptures,TArray<TPromise<FComputeFrameworkKernelTiming>> InKernelTimingPromises,const UObject * OwnerPointer=nullptr)
```

[Разбор связанной реализации](symbols-0602.md#sym-601558)

Комментарий исходника

```
Enqueue a compute graph for execution.
```

<a id="sym-601358"></a>

## FComputeGraphTaskWorker::Abort

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeGraphWorker.h, строка 39 · prototype

```
void FComputeGraphTaskWorker::Abort(const UObject * OwnerPointer)
```

[Разбор связанной реализации](symbols-0602.md#sym-601559)

<a id="sym-601359"></a>

## FComputeGraphTaskWorker::HasWork

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeGraphWorker.h, строка 42 · prototype

```
bool FComputeGraphTaskWorker::HasWork(FName InExecutionGroupName) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601560)

Комментарий исходника

```
Has enqueued compute graph work.
```

<a id="sym-601360"></a>

## FComputeGraphTaskWorker::SubmitWork

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeGraphWorker.h, строка 45 · prototype

```
void FComputeGraphTaskWorker::SubmitWork(FComputeContext & Context)
```

[Разбор связанной реализации](symbols-0602.md#sym-601561)

Комментарий исходника

```
Submit enqueued compute graph work.
```

<a id="sym-601361"></a>

## FComputeGraphTaskWorker::UpdateReadbacks

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeGraphWorker.h, строка 49 · prototype

```
void FComputeGraphTaskWorker::UpdateReadbacks()
```

[Разбор связанной реализации](symbols-0602.md#sym-601564)

Комментарий исходника

```
Poll active readbacks and execute callbacks for ready ones.
```

<a id="sym-601362"></a>

## FComputeGraphTaskWorker::FGraphInvocation::SendNullKernelTimings

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeGraphWorker.h, строка 75 · prototype

```
void FComputeGraphTaskWorker::FGraphInvocation::SendNullKernelTimings() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601565)

Комментарий исходника

```
Fulfills any remaining promises with a zero result so consumers don't block, then clears the array.
 Called on validation failure (!bIsValid path) and explicitly from Abort() before the invocation is removed.
```

<a id="sym-601363"></a>

## FComputeGraphTaskWorker::FGraphInvocation::~FGraphInvocation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeGraphWorker.h, строка 78 · prototype

```
FComputeGraphTaskWorker::FGraphInvocation::~FGraphInvocation()
```

[Разбор связанной реализации](symbols-0602.md#sym-601566)

<a id="sym-601364"></a>

## FComputeGraphTaskWorker::FAsyncReadback::~FAsyncReadback

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeGraphWorker.h, строка 124 · prototype

```
FComputeGraphTaskWorker::FAsyncReadback::~FAsyncReadback()
```

[Разбор связанной реализации](symbols-0602.md#sym-601567)

<a id="sym-601365"></a>

## FComputeKernelShader::DECLARE_SHADER_TYPE

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShader.h, строка 17 · prototype

```
FComputeKernelShader::DECLARE_SHADER_TYPE(FComputeKernelShader,ComputeKernel)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-601366"></a>

## FComputeKernelShader::FComputeKernelShader

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShader.h, строка 20 · prototype

```
FComputeKernelShader::FComputeKernelShader()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-601367"></a>

## FComputeKernelShader::FComputeKernelShader

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShader.h, строка 21 · prototype

```
FComputeKernelShader::FComputeKernelShader(const FComputeKernelShaderType::CompiledShaderInitializerType & Initializer)
```

Реализация для этой записи пока не установлена.

<a id="sym-601368"></a>

## FComputeKernelShaderMapCompileResults::FComputeKernelShaderMapCompileResults

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShaderCompilationManager.h, строка 11 · function

```
FComputeKernelShaderMapCompileResults::FComputeKernelShaderMapCompileResults()
```

AST · строки 11–15

```
11 Инициализирует — : NumJobsQueued(0), bAllJobsSucceeded(true), bRecreateComponentRenderStateOnCompletion(false)
15 Пустое тело функции.
```

<a id="sym-601369"></a>

## FComputeKernelShaderMapFinalizeResults::FComputeKernelShaderMapFinalizeResults

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShaderCompilationManager.h, строка 29 · function

```
FComputeKernelShaderMapFinalizeResults::FComputeKernelShaderMapFinalizeResults(const FComputeKernelShaderMapCompileResults & InCompileResults)
```

AST · строки 29–32

```
29 Инициализирует — : FComputeKernelShaderMapCompileResults(InCompileResults), FinalizeJobIndex(0)
32 Пустое тело функции.
```

<a id="sym-601370"></a>

## FComputeKernelShaderCompilationManager::Tick

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShaderCompilationManager.h, строка 41 · prototype

```
void FComputeKernelShaderCompilationManager::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0602.md#sym-601575)

<a id="sym-601371"></a>

## FComputeKernelShaderCompilationManager::AddJobs

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShaderCompilationManager.h, строка 42 · prototype

```
void FComputeKernelShaderCompilationManager::AddJobs(TArray<FShaderCommonCompileJobPtr> InNewJobs)
```

[Разбор связанной реализации](symbols-0602.md#sym-601576)

<a id="sym-601372"></a>

## FComputeKernelShaderCompilationManager::FinishCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShaderCompilationManager.h, строка 43 · prototype

```
void FComputeKernelShaderCompilationManager::FinishCompilation(const TCHAR * InKernelName,const TArray<int32> & ShaderMapIdsToFinishCompiling)
```

[Разбор связанной реализации](symbols-0602.md#sym-601582)

<a id="sym-601373"></a>

## FComputeKernelShaderCompilationManager::CancelCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShaderCompilationManager.h, строка 44 · prototype

```
void FComputeKernelShaderCompilationManager::CancelCompilation(const TCHAR * InKernelName,const TArray<int32> & ShaderMapIdsToCancelCompiling)
```

[Разбор связанной реализации](symbols-0602.md#sym-601584)

<a id="sym-601374"></a>

## FComputeKernelShaderCompilationManager::ProcessAsyncResults

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShaderCompilationManager.h, строка 47 · prototype

```
void FComputeKernelShaderCompilationManager::ProcessAsyncResults()
```

[Разбор связанной реализации](symbols-0602.md#sym-601577)

<a id="sym-601375"></a>

## FComputeKernelShaderCompilationManager::ProcessCompiledComputeKernelShaderMaps

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShaderCompilationManager.h, строка 48 · prototype

```
void FComputeKernelShaderCompilationManager::ProcessCompiledComputeKernelShaderMaps(TMap<int32,FComputeKernelShaderMapFinalizeResults> & CompiledShaderMaps,float TimeBudget)
```

[Разбор связанной реализации](symbols-0602.md#sym-601580)

<a id="sym-601376"></a>

## FComputeKernelShaderPermutationParameters::FComputeKernelShaderPermutationParameters

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShaderType.h, строка 20 · function

```
FComputeKernelShaderPermutationParameters::FComputeKernelShaderPermutationParameters(EShaderPlatform InPlatform)
```

AST · строки 20–23

```
21 Инициализирует — : FShaderPermutationParameters(InPlatform)
22 Пустое тело функции.
```

<a id="sym-601377"></a>

## FComputeKernelShaderType::FParameters::FParameters

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShaderType.h, строка 33 · function

```
FComputeKernelShaderType::FParameters::FParameters(const FShaderParametersMetadata & InShaderParamMetadata)
```

AST · строки 33–38

```
36 Инициализирует — : ShaderParamMetadata(InShaderParamMetadata)
37 Пустое тело функции.
```

<a id="sym-601378"></a>

## FComputeKernelShaderType::CompiledShaderInitializerType::CompiledShaderInitializerType

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShaderType.h, строка 45 · function

```
FComputeKernelShaderType::CompiledShaderInitializerType::CompiledShaderInitializerType(const FShaderType * InType,const FParameters * InParameters,int32 InPermutationId,const FShaderCompilerOutput & CompilerOutput,uint64 InComputeKernelShaderMapHash,const FString & InDebugDescription)
```

AST · строки 45–64

```
53 Инициализирует — : FGlobalShaderType::CompiledShaderInitializerType( InType, InParameters, InPermutationId, CompilerOutput, InComputeKernelShaderMapHash, nullptr, nullptr ) , DebugDescription(InDebugDescription)
63 Пустое тело функции.
```

<a id="sym-601379"></a>

## FComputeKernelShaderType::FComputeKernelShaderType

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShaderType.h, строка 67 · function

```
FComputeKernelShaderType::FComputeKernelShaderType(FTypeLayoutDesc & InTypeLayout,const TCHAR * InName,const TCHAR * InSourceFilename,const TCHAR * InFunctionName,uint32 InFrequency,int32 InTotalPermutationCount,int32 InTotalSpecializationCount,ConstructSerializedType InConstructSerializedRef,ConstructCompiledType InConstructCompiledRef,ShouldCompilePermutationType InShouldCompilePermutationRef,ShouldPrecachePermutationType InShouldPrecachePermutationRef,GetUnspecializedIdType InGetUnspecializedIdRef,GetSpecializationValuesType InGetSpecializationValuesRef,GetRayTracingPayloadTypeType InGetRayTracingPayloadTypeRef,GetShaderBindingLayoutType InGetShaderBindingLayoutTypeRef,ModifyCompilationEnvironmentType InModifyCompilationEnvironmentRef,ValidateCompiledResultType InValidateCompiledResultRef,GetOverrideJobPriorityType InGetOverrideJobPriorityRef,uint32 InTypeSize,const FShaderParametersMetadata * InRootParametersMetadata=nullptr,GetPermutationIdStringType InGetPermutationIdStringRef=nullptr)
```

AST · строки 67–123

```
93 Инициализирует — : FShaderType( EShaderTypeForDynamicCast::ComputeKernel, InTypeLayout, InName, InSourceFilename, InFunctionName, SF_Compute, InTotalPermutationCount, InTotalSpecializationCount, InConstructSerializedRef, InConstructCompiledRef, InShouldCompilePermutationRef, InShouldPrecachePermutationRef, InGetUnspecializedIdRef, InGetSpecializationValuesRef, InGetRayTracingPayloadTypeRef, InGetShaderBindingLayoutTypeRef, #if WITH_EDITOR InModifyCompilationEnvironmentRef, InValidateCompiledResultRef, InGetOverrideJobPriorityRef, #endif // WITH_EDITOR InTypeSize, InRootParametersMetadata #if WITH_EDITOR , InGetPermutationIdStringRef #endif // WITH_EDITOR )
122 Пустое тело функции.
```

<a id="sym-601380"></a>

## FComputeKernelShaderType::BeginCompileShader

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShaderType.h, строка 126 · prototype

```
void FComputeKernelShaderType::BeginCompileShader(uint32 ShaderMapId,int32 PermutationId,const FComputeKernelResource * InKernel,FSharedShaderCompilerEnvironment * InCompilationEnvironment,EShaderPlatform Platform,TArray<FShaderCommonCompileJobPtr> & InOutNewJobs,FShaderTarget Target)
```

[Разбор связанной реализации](symbols-0602.md#sym-601591)

<a id="sym-601381"></a>

## FComputeKernelShaderType::FinishCompileShader

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShaderType.h, строка 139 · prototype

```
FShader * FComputeKernelShaderType::FinishCompileShader(uint64 InComputeKernelShaderMapHash,const FShaderCompileJob & CurrentJob,const FString & InDebugDescription) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601592)

Комментарий исходника

```
Either creates a new instance of this type or returns an equivalent existing shader.
```

<a id="sym-601382"></a>

## FComputeKernelShaderType::ShouldCache

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShaderType.h, строка 150 · function

```
bool FComputeKernelShaderType::ShouldCache(EShaderPlatform InPlatform,const FComputeKernelResource * Kernel) const
```

AST · строки 150–153

```
152 Возвращает ShouldCompilePermutation(FComputeKernelShaderPermutationParameters(InPlatform))
```

<a id="sym-601383"></a>

## FComputeKernelShaderType::SetupCompileEnvironment

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShaderType.h, строка 162 · function

```
void FComputeKernelShaderType::SetupCompileEnvironment(EShaderPlatform InPlatform,const FComputeKernelResource * Kernel,FShaderCompilerEnvironment & OutEnvironment) const
```

AST · строки 162–165

```
164 Вызывает ModifyCompilationEnvironment(FComputeKernelShaderPermutationParameters(InPlatform), OutEnvironment)
```

<a id="sym-601384"></a>

## FComputeKernelCompilationOutput::DECLARE_TYPE_LAYOUT

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 30 · prototype

```
FComputeKernelCompilationOutput::DECLARE_TYPE_LAYOUT(FComputeKernelCompilationOutput,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-601385"></a>

## FComputeKernelCompilationOutput::FComputeKernelCompilationOutput

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 32 · function

```
FComputeKernelCompilationOutput::FComputeKernelCompilationOutput()
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-601386"></a>

## FComputeKernelShaderMapId::DECLARE_TYPE_LAYOUT

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 39 · prototype

```
FComputeKernelShaderMapId::DECLARE_TYPE_LAYOUT(FComputeKernelShaderMapId,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-601387"></a>

## FComputeKernelShaderMapId::LAYOUT_FIELD

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 42 · prototype

```
FComputeKernelShaderMapId::LAYOUT_FIELD(ERHIFeatureLevel::Type,FeatureLevel)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Feature level that the shader map is going to be compiled for.
```

<a id="sym-601388"></a>

## FComputeKernelShaderMapId::LAYOUT_FIELD

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 47 · prototype

```
FComputeKernelShaderMapId::LAYOUT_FIELD(uint64,ShaderCodeHash)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The hash computed from the shader code generated by the library.
```

<a id="sym-601389"></a>

## FComputeKernelShaderMapId::LAYOUT_FIELD

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 50 · prototype

```
FComputeKernelShaderMapId::LAYOUT_FIELD(TMemoryImageArray<FShaderTypeDependency>,ShaderTypeDependencies)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Shader types of shaders that are inlined in this shader map in the DDC.
```

<a id="sym-601390"></a>

## FComputeKernelShaderMapId::LAYOUT_FIELD

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 55 · prototype

```
FComputeKernelShaderMapId::LAYOUT_FIELD(FPlatformTypeLayoutParameters,LayoutParams)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Type layout parameters of the memory image
```

<a id="sym-601391"></a>

## FComputeKernelShaderMapId::FComputeKernelShaderMapId

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 58 · function

```
FComputeKernelShaderMapId::FComputeKernelShaderMapId()
```

AST · строки 58–60

```
59 Инициализирует — : FeatureLevel(ERHIFeatureLevel::SM5)
60 Пустое тело функции.
```

<a id="sym-601392"></a>

## FComputeKernelShaderMapId::~FComputeKernelShaderMapId

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 62 · prototype

```
FComputeKernelShaderMapId::~FComputeKernelShaderMapId()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-601393"></a>

## FComputeKernelShaderMapId::SetShaderDependencies

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 65 · prototype

```
void FComputeKernelShaderMapId::SetShaderDependencies(const TArray<FShaderType * > & InShaderTypes,EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-0602.md#sym-601645)

<a id="sym-601394"></a>

## GetTypeHash

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 70 · function

```
uint32 GetTypeHash(const FComputeKernelShaderMapId & Ref)
```

Возвращает результат GetTypeHash с аргументами Ref.ShaderCodeHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает GetTypeHash(Ref.ShaderCodeHash)
```

<a id="sym-601395"></a>

## FComputeKernelShaderMapId::GetSizeBytes

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 75 · function

```
SIZE_T FComputeKernelShaderMapId::GetSizeBytes() const
```

AST · строки 75–78

```
77 Возвращает sizeof(*this) + ShaderTypeDependencies.GetAllocatedSize()
```

<a id="sym-601396"></a>

## FComputeKernelShaderMapId::GetComputeKernelHash

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 81 · prototype

```
uint64 FComputeKernelShaderMapId::GetComputeKernelHash() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601588)

Комментарий исходника

```
Hashes the kernel specific part of this shader map Id.
```

<a id="sym-601397"></a>

## FComputeKernelShaderMapId::operator ==

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 89 · prototype

```
bool FComputeKernelShaderMapId::operator ==(const FComputeKernelShaderMapId & InReferenceSet) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601589)

Комментарий исходника

```
Tests this set against another for equality, disregarding override settings.

@param InReferenceSet	The set to compare against
@return					true if the sets are equal
```

<a id="sym-601398"></a>

## FComputeKernelShaderMapId::operator !=

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 91 · function

```
bool FComputeKernelShaderMapId::operator !=(const FComputeKernelShaderMapId & InReferenceSet) const
```

AST · строки 91–94

```
93 Возвращает !(*this == InReferenceSet)
```

<a id="sym-601399"></a>

## FComputeKernelShaderMapId::AppendKeyString

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 98 · prototype

```
void FComputeKernelShaderMapId::AppendKeyString(FString & OutKeyString) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601590)

Комментарий исходника

```
Appends string representations of this Id to a key string.
```

<a id="sym-601400"></a>

## FComputeKernelShaderMapId::ContainsShaderType

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 102 · prototype

```
bool FComputeKernelShaderMapId::ContainsShaderType(const FShaderType * ShaderType) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601646)

Комментарий исходника

```
Returns true if the requested shader type is a dependency of this shader map Id.
```

<a id="sym-601401"></a>

## FComputeKernelShaderMapContent::DECLARE_TYPE_LAYOUT

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 109 · prototype

```
FComputeKernelShaderMapContent::DECLARE_TYPE_LAYOUT(FComputeKernelShaderMapContent,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-601402"></a>

## FComputeKernelShaderMapContent::FComputeKernelShaderMapContent

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 111 · function

```
FComputeKernelShaderMapContent::FComputeKernelShaderMapContent(EShaderPlatform InPlatform)
```

AST · строки 111–111

```
111 Инициализирует — : Super(InPlatform)
111 Пустое тело функции.
```

<a id="sym-601403"></a>

## FComputeKernelShaderMapContent::LAYOUT_FIELD

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 114 · prototype

```
FComputeKernelShaderMapContent::LAYOUT_FIELD(FMemoryImageString,FriendlyName)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The kernel's user friendly name
```

<a id="sym-601404"></a>

## FComputeKernelShaderMapContent::LAYOUT_FIELD

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 117 · prototype

```
FComputeKernelShaderMapContent::LAYOUT_FIELD(FComputeKernelShaderMapId,ShaderMapId)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The static parameter set that this shader map was compiled with
```

<a id="sym-601405"></a>

## FComputeKernelShaderMapContent::LAYOUT_FIELD

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 120 · prototype

```
FComputeKernelShaderMapContent::LAYOUT_FIELD(FComputeKernelCompilationOutput,CompilationOutput)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Shader compilation output
```

<a id="sym-601406"></a>

## FComputeKernelShaderMap::FindId

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 138 · prototype

```
TRefCountPtr<FComputeKernelShaderMap> FComputeKernelShaderMap::FindId(const FComputeKernelShaderMapId & InShaderMapId,EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-0602.md#sym-601593)

Комментарий исходника

```
Finds the shader map for a kernel.
@param InShaderMapId - Id to find
@param Platform - The platform to lookup for
@return nullptr if no cached shader map was found.
```

<a id="sym-601407"></a>

## FComputeKernelShaderMap::GetShader

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 141 · function

```
TShaderRef<ShaderType> FComputeKernelShaderMap::GetShader(int32 PermutationId) const
```

AST · строки 141–141

```
141 Возвращает TShaderRef<ShaderType>(GetContent()->GetShader<ShaderType>(PermutationId), *this)
```

<a id="sym-601408"></a>

## FComputeKernelShaderMap::GetShader

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 142 · function

```
TShaderRef<FShader> FComputeKernelShaderMap::GetShader(FShaderType * ShaderType,int32 PermutationId) const
```

AST · строки 142–142

```
142 Возвращает TShaderRef<FShader>(GetContent()->GetShader(ShaderType, PermutationId), *this)
```

<a id="sym-601409"></a>

## FComputeKernelShaderMap::LoadFromDerivedDataCache

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 149 · prototype

```
void FComputeKernelShaderMap::LoadFromDerivedDataCache(const FComputeKernelResource * InKernel,const FComputeKernelShaderMapId & InShaderMapId,EShaderPlatform InPlatform,TRefCountPtr<FComputeKernelShaderMap> & InOutShaderMap)
```

[Разбор связанной реализации](symbols-0602.md#sym-601595)

Комментарий исходника

```
Attempts to load the shader map for the given kernel from the Derived Data Cache.
If InOutShaderMap is valid, attempts to load the individual missing shaders instead.
```

<a id="sym-601410"></a>

## FComputeKernelShaderMap::FComputeKernelShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 152 · prototype

```
FComputeKernelShaderMap::FComputeKernelShaderMap()
```

[Разбор связанной реализации](symbols-0602.md#sym-601609)

<a id="sym-601411"></a>

## FComputeKernelShaderMap::~FComputeKernelShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 153 · prototype

```
FComputeKernelShaderMap::~FComputeKernelShaderMap()
```

[Разбор связанной реализации](symbols-0602.md#sym-601610)

<a id="sym-601412"></a>

## FComputeKernelShaderMap::Compile

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 162 · prototype

```
void FComputeKernelShaderMap::Compile(FComputeKernelResource * InKernel,const FComputeKernelShaderMapId & InShaderMapId,TRefCountPtr<FSharedShaderCompilerEnvironment> InCompilationEnvironment,const FComputeKernelCompilationOutput & InCompilationOutput,EShaderPlatform InPlatform,bool bSynchronousCompile,bool bApplyCompletedShaderMapForRendering)
```

[Разбор связанной реализации](symbols-0602.md#sym-601597)

Комментарий исходника

```
Compiles the shaders for a kernel and caches them in this shader map.
@param InKernel - The kernel to compile shaders for.
@param InShaderMapId - the set of static parameters to compile for
@param InPlatform - The platform to compile to
```

<a id="sym-601413"></a>

## FComputeKernelShaderMap::ProcessCompilationResults

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 173 · prototype

```
bool FComputeKernelShaderMap::ProcessCompilationResults(const TArray<FShaderCommonCompileJobPtr> & InCompilationResults,int32 & InOutResultIndex,float & InOutTimeBudget)
```

[Разбор связанной реализации](symbols-0602.md#sym-601599)

Комментарий исходника

```
Sorts the incoming compiled jobs into the appropriate shader maps, and finalizes this shader map so that it can be used for rendering.
```

<a id="sym-601414"></a>

## FComputeKernelShaderMap::IsComplete

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 181 · prototype

```
bool FComputeKernelShaderMap::IsComplete(const FComputeKernelResource * InKernel,bool bSilent)
```

[Разбор связанной реализации](symbols-0602.md#sym-601602)

Комментарий исходника

```
Checks whether the shader map is missing any shader types necessary for the given kernel.
@param InKernel - The ComputeKernel which is checked.
@return True if the shader map has all of the shader types necessary.
```

<a id="sym-601415"></a>

## FComputeKernelShaderMap::TryToAddToExistingCompilationTask

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 190 · prototype

```
bool FComputeKernelShaderMap::TryToAddToExistingCompilationTask(FComputeKernelResource * InKernel)
```

[Разбор связанной реализации](symbols-0602.md#sym-601600)

Комментарий исходника

```
Checks to see if the shader map is already being compiled for another kernel, and if so
adds the specified kernel to the list to be applied to once the compile finishes.
@param InKernel - The ComputeKernel we also wish to apply the compiled shader map to.
@return True if the shader map was being compiled and we added it to the list to be applied.
```

<a id="sym-601416"></a>

## FComputeKernelShaderMap::GetShaderList

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 194 · prototype

```
void FComputeKernelShaderMap::GetShaderList(TMap<FShaderId,TShaderRef<FShader>> & OutShaders) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601603)

Комментарий исходника

```
Builds a list of the shaders in a shader map.
```

<a id="sym-601417"></a>

## FComputeKernelShaderMap::GetShaderList

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 195 · prototype

```
void FComputeKernelShaderMap::GetShaderList(TMap<FHashedName,TShaderRef<FShader>> & OutShaders) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601604)

<a id="sym-601418"></a>

## FComputeKernelShaderMap::GetShaderPipelineList

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 196 · prototype

```
void FComputeKernelShaderMap::GetShaderPipelineList(TArray<FShaderPipelineRef> & OutShaderPipelines) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601605)

<a id="sym-601419"></a>

## FComputeKernelShaderMap::Register

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 199 · prototype

```
void FComputeKernelShaderMap::Register(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-0602.md#sym-601606)

Комментарий исходника

```
Registers a ComputeKernel shader map in the global map so it can be used.
```

<a id="sym-601420"></a>

## FComputeKernelShaderMap::AddRef

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 202 · prototype

```
void FComputeKernelShaderMap::AddRef()
```

[Разбор связанной реализации](symbols-0602.md#sym-601607)

Комментарий исходника

```
Reference counting.
```

<a id="sym-601421"></a>

## FComputeKernelShaderMap::Release

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 203 · prototype

```
void FComputeKernelShaderMap::Release()
```

[Разбор связанной реализации](symbols-0602.md#sym-601608)

<a id="sym-601422"></a>

## FComputeKernelShaderMap::RemovePending

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 207 · prototype

```
void FComputeKernelShaderMap::RemovePending(FComputeKernelResource * InKernel)
```

[Разбор связанной реализации](symbols-0602.md#sym-601612)

Комментарий исходника

```
Removes a kernel from ComputeKernelShaderMapsBeingCompiled.
```

<a id="sym-601423"></a>

## FComputeKernelShaderMap::Serialize

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 211 · prototype

```
bool FComputeKernelShaderMap::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0602.md#sym-601611)

Комментарий исходника

```
Serializes the shader map.
```

<a id="sym-601424"></a>

## FComputeKernelShaderMap::SaveToDerivedDataCache

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 215 · prototype

```
void FComputeKernelShaderMap::SaveToDerivedDataCache()
```

[Разбор связанной реализации](symbols-0602.md#sym-601596)

Комментарий исходника

```
Saves this shader map to the derived data cache.
```

<a id="sym-601425"></a>

## FComputeKernelShaderMap::GetShaderMapId

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 219 · function

```
const FComputeKernelShaderMapId & FComputeKernelShaderMap::GetShaderMapId() const
```

Границы Ctags · строки 219–219

```
219 Возвращает GetContent()->ShaderMapId
```

<a id="sym-601426"></a>

## FComputeKernelShaderMap::GetShaderPlatform

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 220 · function

```
EShaderPlatform FComputeKernelShaderMap::GetShaderPlatform() const
```

AST · строки 220–220

```
220 Возвращает GetContent()->GetShaderPlatform()
```

<a id="sym-601427"></a>

## FComputeKernelShaderMap::GetFriendlyName

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 221 · function

```
const FMemoryImageString & FComputeKernelShaderMap::GetFriendlyName() const
```

Границы Ctags · строки 221–221

```
221 Возвращает GetContent()->FriendlyName
```

<a id="sym-601428"></a>

## FComputeKernelShaderMap::GetCompilingId

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 222 · function

```
uint32 FComputeKernelShaderMap::GetCompilingId() const
```

AST · строки 222–222

```
222 Возвращает CompilingId
```

<a id="sym-601429"></a>

## FComputeKernelShaderMap::IsCompilationFinalized

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 223 · function

```
bool FComputeKernelShaderMap::IsCompilationFinalized() const
```

AST · строки 223–223

```
223 Возвращает bCompilationFinalized
```

<a id="sym-601430"></a>

## FComputeKernelShaderMap::CompiledSuccessfully

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 224 · function

```
bool FComputeKernelShaderMap::CompiledSuccessfully() const
```

AST · строки 224–224

```
224 Возвращает bCompiledSuccessfully
```

<a id="sym-601431"></a>

## FComputeKernelShaderMap::IsValid

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 226 · function

```
bool FComputeKernelShaderMap::IsValid() const
```

AST · строки 226–229

```
228 Возвращает bCompilationFinalized && bCompiledSuccessfully && !bDeletedThroughDeferredCleanup
```

<a id="sym-601432"></a>

## FComputeKernelShaderMap::GetNumRefs

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 231 · function

```
int32 FComputeKernelShaderMap::GetNumRefs() const
```

AST · строки 231–231

```
231 Возвращает NumRefs
```

<a id="sym-601433"></a>

## FComputeKernelShaderMap::GetCompilingId

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 232 · function

```
uint32 FComputeKernelShaderMap::GetCompilingId()
```

AST · строки 232–232

```
232 Возвращает CompilingId
```

<a id="sym-601434"></a>

## FComputeKernelShaderMap::GetInFlightShaderMaps

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 235 · function

```
TMap<TRefCountPtr<FComputeKernelShaderMap>,TArray<FComputeKernelResource * >> & FComputeKernelShaderMap::GetInFlightShaderMaps()
```

Границы Ctags · строки 235–240

```
238 Вызывает check(IsInGameThread())
239 Возвращает ComputeKernelShaderMapsBeingCompiled
```

<a id="sym-601435"></a>

## FComputeKernelShaderMap::SetCompiledSuccessfully

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 242 · function

```
void FComputeKernelShaderMap::SetCompiledSuccessfully(bool bSuccess)
```

Выполняет присваивание bCompiledSuccessfully из bSuccess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–242

```
242 Записывает в bCompiledSuccessfully значение bSuccess
```

<a id="sym-601436"></a>

## FComputeKernelShaderMap::ProcessCompilationResultsForSingleJob

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 290 · prototype

```
FShader * FComputeKernelShaderMap::ProcessCompilationResultsForSingleJob(FShaderCompileJob & InSingleJob,uint64 InShaderMapHash)
```

[Разбор связанной реализации](symbols-0602.md#sym-601598)

<a id="sym-601437"></a>

## FComputeKernelShaderMap::IsComputeKernelShaderComplete

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 293 · prototype

```
bool FComputeKernelShaderMap::IsComputeKernelShaderComplete(const FComputeKernelResource * InKernel,const FComputeKernelShaderType * InShaderType,bool bSilent)
```

[Разбор связанной реализации](symbols-0602.md#sym-601601)

<a id="sym-601438"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 299 · prototype

```
DECLARE_DELEGATE_OneParam(FOnComputeKernelCompilationComplete,FComputeKernelResource const *)
```

Явное объявление · строки 299–299

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComputeKernelCompilationComplete,FComputeKernelResource const *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-601439"></a>

## FComputeKernelResource::FComputeKernelResource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 307 · prototype

```
FComputeKernelResource::FComputeKernelResource()
```

[Разбор связанной реализации](symbols-0602.md#sym-601616)

<a id="sym-601440"></a>

## FComputeKernelResource::~FComputeKernelResource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 308 · prototype

```
FComputeKernelResource::~FComputeKernelResource()
```

[Разбор связанной реализации](symbols-0602.md#sym-601617)

<a id="sym-601441"></a>

## FComputeKernelResource::CacheShaders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 314 · prototype

```
bool FComputeKernelResource::CacheShaders(EShaderPlatform InPlatform,const ITargetPlatform * TargetPlatform,bool bApplyCompletedShaderMapForRendering,bool bSynchronous)
```

[Разбор связанной реализации](symbols-0602.md#sym-601636)

Комментарий исходника

```
Caches the shaders for this kernel with no static parameters on the given platform.
This is used by UComputeKernel
```

<a id="sym-601442"></a>

## FComputeKernelResource::CacheShaders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 315 · prototype

```
bool FComputeKernelResource::CacheShaders(const FComputeKernelShaderMapId & InShaderMapId,EShaderPlatform InPlatform,bool bApplyCompletedShaderMapForRendering,bool bSynchronous)
```

[Разбор связанной реализации](symbols-0602.md#sym-601637)

<a id="sym-601443"></a>

## FComputeKernelResource::CacheInlineShaders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 316 · prototype

```
bool FComputeKernelResource::CacheInlineShaders(EShaderPlatform InPlatform)
```

[Разбор связанной реализации](symbols-0602.md#sym-601639)

<a id="sym-601444"></a>

## FComputeKernelResource::ShouldCache

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 326 · prototype

```
bool FComputeKernelResource::ShouldCache(EShaderPlatform InPlatform,const FShaderType * InShaderType) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601619)

Комментарий исходника

```
Should the shader for this kernel with the given platform and shader type combination be compiled

@param InPlatform		The platform currently being compiled for
@param InShaderType		Which shader is being compiled

@return true if the shader should be compiled
```

<a id="sym-601445"></a>

## FComputeKernelResource::SerializeShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 328 · prototype

```
void FComputeKernelResource::SerializeShaderMap(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0602.md#sym-601630)

<a id="sym-601446"></a>

## FComputeKernelResource::ReleaseShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 331 · prototype

```
void FComputeKernelResource::ReleaseShaderMap()
```

[Разбор связанной реализации](symbols-0602.md#sym-601627)

Комментарий исходника

```
Releases this kernel's shader map.  Must only be called on ComputeKernels not exposed to the rendering thread!
```

<a id="sym-601447"></a>

## FComputeKernelResource::DiscardShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 334 · prototype

```
void FComputeKernelResource::DiscardShaderMap()
```

[Разбор связанной реализации](symbols-0602.md#sym-601629)

Комментарий исходника

```
Discards loaded shader maps if the application can't render
```

<a id="sym-601448"></a>

## FComputeKernelResource::GetDependentShaderTypes

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 336 · prototype

```
void FComputeKernelResource::GetDependentShaderTypes(EShaderPlatform InPlatform,TArray<FShaderType * > & OutShaderTypes) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601625)

<a id="sym-601449"></a>

## FComputeKernelResource::GetShaderMapId

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 337 · prototype

```
void FComputeKernelResource::GetShaderMapId(EShaderPlatform InPlatform,const ITargetPlatform * TargetPlatform,FComputeKernelShaderMapId & OutId) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601626)

<a id="sym-601450"></a>

## FComputeKernelResource::Invalidate

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 339 · prototype

```
void FComputeKernelResource::Invalidate()
```

[Разбор связанной реализации](symbols-0602.md#sym-601623)

<a id="sym-601451"></a>

## FComputeKernelResource::IsPersistent

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 344 · function

```
bool FComputeKernelResource::IsPersistent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 344–344

```
344 Возвращает true
```

<a id="sym-601452"></a>

## FComputeKernelResource::NotifyCompilationFinished

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 349 · prototype

```
void FComputeKernelResource::NotifyCompilationFinished(FString const & ResultMessage)
```

[Разбор связанной реализации](symbols-0602.md#sym-601620)

Комментарий исходника

```
Called when compilation finishes, after the GameThreadShaderMap is set and the render command to set the RenderThreadShaderMap is queued
```

<a id="sym-601453"></a>

## FComputeKernelResource::CancelCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 355 · prototype

```
void FComputeKernelResource::CancelCompilation()
```

[Разбор связанной реализации](symbols-0602.md#sym-601621)

Комментарий исходника

```
Cancels all outstanding compilation jobs
```

<a id="sym-601454"></a>

## FComputeKernelResource::FinishCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 360 · prototype

```
void FComputeKernelResource::FinishCompilation()
```

[Разбор связанной реализации](symbols-0602.md#sym-601640)

Комментарий исходника

```
Blocks until compilation has completed. Returns immediately if a compilation is not outstanding.
```

<a id="sym-601455"></a>

## FComputeKernelResource::IsCompilationFinished

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 368 · prototype

```
bool FComputeKernelResource::IsCompilationFinished() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601635)

Комментарий исходника

```
Checks if the compilation for this shader is finished

@return returns true if compilation is complete false otherwise
```

<a id="sym-601456"></a>

## FComputeKernelResource::GetCompilationResults

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 371 · function

```
FComputeKernelCompileResults const & FComputeKernelResource::GetCompilationResults() const
```

Границы Ctags · строки 371–371

```
371 Возвращает CompilationResults
```

<a id="sym-601457"></a>

## FComputeKernelResource::SetCompilationResults

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 372 · function

```
void FComputeKernelResource::SetCompilationResults(FComputeKernelCompileResults const & InCompilationResults)
```

Выполняет присваивание CompilationResults из InCompilationResults. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 372–372

```
372 Записывает в CompilationResults значение InCompilationResults
```

<a id="sym-601458"></a>

## FComputeKernelResource::GetFeatureLevel

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 374 · function

```
ERHIFeatureLevel::Type FComputeKernelResource::GetFeatureLevel() const
```

AST · строки 374–374

```
374 Возвращает FeatureLevel
```

<a id="sym-601459"></a>

## FComputeKernelResource::GetGameThreadShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 376 · function

```
FComputeKernelShaderMap * FComputeKernelResource::GetGameThreadShaderMap() const
```

AST · строки 376–380

```
378 Вызывает checkSlow(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
379 Возвращает GameThreadShaderMap
```

<a id="sym-601460"></a>

## FComputeKernelResource::GetOwnerFName

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 383 · function

```
FName FComputeKernelResource::GetOwnerFName() const
```

AST · строки 383–386

```
385 Возвращает AssetPath
```

<a id="sym-601461"></a>

## FComputeKernelResource::SetGameThreadShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 389 · function

```
void FComputeKernelResource::SetGameThreadShaderMap(FComputeKernelShaderMap * InShaderMap)
```

AST · строки 389–397

```
391 Вызывает checkSlow(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
392 Записывает в GameThreadShaderMap значение InShaderMap
393 Если (LIKELY(GameThreadShaderMap))
395   Вызывает GameThreadShaderMap->GetResource()->SetOwnerName(GetOwnerFName())
```

<a id="sym-601462"></a>

## FComputeKernelResource::SetRenderingThreadShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 400 · prototype

```
void FComputeKernelResource::SetRenderingThreadShaderMap(FComputeKernelShaderMap * InShaderMap)
```

[Разбор связанной реализации](symbols-0602.md#sym-601634)

Комментарий исходника

```
Note: SetGameThreadShaderMap must also be called with the same value, but from the game thread.
```

<a id="sym-601463"></a>

## FComputeKernelResource::AddCompileId

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 402 · function

```
void FComputeKernelResource::AddCompileId(uint32 InIdentifier)
```

Передаёт управление OutstandingCompileShaderMapIds.Add с аргументами InIdentifier. Сам вызов записан как отдельная инструкция.

AST · строки 402–405

```
404 Вызывает OutstandingCompileShaderMapIds.Add(InIdentifier)
```

<a id="sym-601464"></a>

## FComputeKernelResource::SetInlineShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 407 · function

```
void FComputeKernelResource::SetInlineShaderMap(FComputeKernelShaderMap * InShaderMap)
```

AST · строки 407–418

```
409 Вызывает checkSlow(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
410 Записывает в GameThreadShaderMap значение InShaderMap
411 Если (LIKELY(GameThreadShaderMap))
413   Вызывает GameThreadShaderMap->GetResource()->SetOwnerName(GetOwnerFName())
415 Записывает в bContainsInlineShaders значение true
416 Записывает в bLoadedCookedShaderMapId значение true
417 Записывает в CookedShaderMapId значение InShaderMap->GetShaderMapId()
```

<a id="sym-601465"></a>

## FComputeKernelResource::RemoveOutstandingCompileId

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 420 · prototype

```
void FComputeKernelResource::RemoveOutstandingCompileId(const int32 InOldOutstandingCompileShaderMapId)
```

[Разбор связанной реализации](symbols-0602.md#sym-601622)

<a id="sym-601466"></a>

## FComputeKernelResource::GetHLSLSource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 427 · function

```
bool FComputeKernelResource::GetHLSLSource(FString & OutSource) const
```

AST · строки 427–431

```
429 Записывает в OutSource значение ShaderSource
430 Возвращает true
```

<a id="sym-601467"></a>

## FComputeKernelResource::GetHLSLSource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 433 · function

```
const FString & FComputeKernelResource::GetHLSLSource() const
```

Границы Ctags · строки 433–436

```
435 Возвращает ShaderSource
```

<a id="sym-601468"></a>

## FComputeKernelResource::GetEntryPoint

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 438 · function

```
const FString & FComputeKernelResource::GetEntryPoint() const
```

Границы Ctags · строки 438–441

```
440 Возвращает ShaderEntryPoint
```

<a id="sym-601469"></a>

## FComputeKernelResource::GetFriendlyName

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 443 · function

```
const FString & FComputeKernelResource::GetFriendlyName() const
```

Границы Ctags · строки 443–443

```
443 Возвращает FriendlyName
```

<a id="sym-601470"></a>

## FComputeKernelResource::GetNumPermutations

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 445 · prototype

```
int32 FComputeKernelResource::GetNumPermutations() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601632)

<a id="sym-601471"></a>

## FComputeKernelResource::SetupResource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 447 · prototype

```
void FComputeKernelResource::SetupResource(ERHIFeatureLevel::Type InFeatureLevel,FString const & InFriendlyName,FString const & InShaderEntryPoint,FString const & InShaderHashKey,FString const & InShaderSource,TMap<FString,FString> const & InAdditionalSources,TMap<FString,FString> const & InGeneratedSources,TSharedPtr<FComputeKernelDefinitionSet> & InShaderDefinitionSet,TSharedPtr<FComputeKernelPermutationVector> & InShaderPermutationVector,TUniquePtr<FShaderParametersMetadataAllocations> & InShaderParameterMetadataAllocations,FShaderParametersMetadata * InShaderParameterMetadata,FName const & InAssetPath)
```

[Разбор связанной реализации](symbols-0602.md#sym-601631)

<a id="sym-601472"></a>

## FComputeKernelResource::SetupCompileEnvironment

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 463 · prototype

```
void FComputeKernelResource::SetupCompileEnvironment(int32 InPermutationId,FShaderCompilerEnvironment & OutShaderEnvironment) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601633)

<a id="sym-601473"></a>

## FComputeKernelResource::GetShaderParamMetadata

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 466 · function

```
const FShaderParametersMetadata * FComputeKernelResource::GetShaderParamMetadata() const
```

AST · строки 466–469

```
468 Возвращает ShaderParameterMetadata
```

<a id="sym-601474"></a>

## FComputeKernelResource::GetShader

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 471 · prototype

```
TShaderRef<FComputeKernelShader> FComputeKernelResource::GetShader(int32 PermutationId) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601641)

<a id="sym-601475"></a>

## FComputeKernelResource::GetShaderGameThread

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 472 · prototype

```
TShaderRef<FComputeKernelShader> FComputeKernelResource::GetShaderGameThread(int32 PermutationId) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601642)

<a id="sym-601476"></a>

## FComputeKernelResource::IsSame

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 474 · prototype

```
bool FComputeKernelResource::IsSame(const FComputeKernelShaderMapId & InId) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601624)

<a id="sym-601477"></a>

## FComputeKernelResource::GetKernelFlags

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 476 · function

```
uint32 FComputeKernelResource::GetKernelFlags() const
```

AST · строки 476–476

```
476 Возвращает KernelFlags
```

<a id="sym-601478"></a>

## FComputeKernelResource::OnCompilationComplete

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 478 · function

```
FOnComputeKernelCompilationComplete & FComputeKernelResource::OnCompilationComplete()
```

Границы Ctags · строки 478–478

```
478 Возвращает OnCompilationCompleteDelegate
```

<a id="sym-601479"></a>

## FComputeKernelResource::GetShaderMapIDsWithUnfinishedCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 485 · prototype

```
void FComputeKernelResource::GetShaderMapIDsWithUnfinishedCompilation(TArray<int32> & OutShaderMapIds)
```

[Разбор связанной реализации](symbols-0602.md#sym-601643)

Комментарий исходника

```
Fills the passed array with IDs of shader maps unfinished compilation jobs.
```

<a id="sym-601480"></a>

## FComputeKernelResource::BeginCompileShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 561 · prototype

```
bool FComputeKernelResource::BeginCompileShaderMap(const FComputeKernelShaderMapId & InShaderMapId,EShaderPlatform InPlatform,TRefCountPtr<FComputeKernelShaderMap> & OutShaderMap,bool bApplyCompletedShaderMapForRendering,bool bSynchronous=false)
```

[Разбор связанной реализации](symbols-0602.md#sym-601644)

Комментарий исходника

```
Compiles this kernel for InPlatform, storing the result in OutShaderMap if the compile was synchronous
```

<a id="sym-601481"></a>

## FComputeKernelResource::SetupShaderCompilationEnvironment

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeKernelShared.h, строка 569 · prototype

```
void FComputeKernelResource::SetupShaderCompilationEnvironment(EShaderPlatform InPlatform,FShaderCompilerEnvironment & OutEnvironment) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601618)

Комментарий исходника

```
Populates OutEnvironment with defines needed to compile shaders for this kernel.
```

<a id="sym-601482"></a>

## FComputeFrameworkSystem::CreateWorkers

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeSystem.h, строка 16 · prototype

```
void FComputeFrameworkSystem::CreateWorkers(FSceneInterface const * InScene,TArray<IComputeTaskWorker * > & OutWorkers)
```

[Разбор связанной реализации](symbols-0602.md#sym-601653)

Комментарий исходника

```
IComputeSystem implementation
```

<a id="sym-601483"></a>

## FComputeFrameworkSystem::DestroyWorkers

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeSystem.h, строка 17 · prototype

```
void FComputeFrameworkSystem::DestroyWorkers(FSceneInterface const * InScene,TArray<IComputeTaskWorker * > & InOutWorkers)
```

[Разбор связанной реализации](symbols-0602.md#sym-601654)

<a id="sym-601484"></a>

## FComputeFrameworkSystem::GetComputeWorker

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeSystem.h, строка 20 · prototype

```
FComputeGraphTaskWorker * FComputeFrameworkSystem::GetComputeWorker(FSceneInterface const * InScene) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601655)

Комментарий исходника

```
Get the FComputeGraphTaskWorker object associated with the Scene.
```

<a id="sym-601485"></a>

## FComputeViewExtension::FComputeViewExtension

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeViewExtension.h, строка 13 · prototype

```
FComputeViewExtension::FComputeViewExtension(const FAutoRegister & AutoReg,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0602.md#sym-601656)

<a id="sym-601486"></a>

## FComputeViewExtension::PostTLASBuild_RenderThread

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeViewExtension.h, строка 16 · prototype

```
void FComputeViewExtension::PostTLASBuild_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0602.md#sym-601657)

Комментарий исходника

```
~ Begin FSceneViewExtensionBase implementation
```

<a id="sym-601487"></a>

## FComputeViewExtension::GetFlags

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFramework/ComputeViewExtension.h, строка 17 · prototype

```
ESceneViewExtensionFlags FComputeViewExtension::GetFlags() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601658)

<a id="sym-601488"></a>

## FComputeFrameworkModule::StartupModule

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFrameworkModule.cpp, строка 21 · function

```
void FComputeFrameworkModule::StartupModule()
```

AST · строки 21–29

```
23 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("ComputeFramework"))->GetBaseDir(), TEXT("Shaders"));
24 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/ComputeFramework"), PluginShaderDir)
26 Вызывает ensure(ComputeSystem == nullptr)
27 Записывает в ComputeSystem значение new class FComputeFrameworkSystem
28 Вызывает ComputeSystemInterface::RegisterSystem(ComputeSystem)
```

<a id="sym-601489"></a>

## FComputeFrameworkModule::ShutdownModule

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeFrameworkModule.cpp, строка 31 · function

```
void FComputeFrameworkModule::ShutdownModule()
```

AST · строки 31–37

```
33 Вызывает ensure(ComputeSystem != nullptr)
34 Вызывает ComputeSystemInterface::UnregisterSystem(ComputeSystem)
35 Операция — delete ComputeSystem
36 Записывает в ComputeSystem значение nullptr
```

<a id="sym-601490"></a>

## UComputeGraph::UComputeGraph

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 35 · prototype

```
UComputeGraph::UComputeGraph()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-601491"></a>

## UComputeGraph::UComputeGraph

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 37 · function

```
UComputeGraph::UComputeGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 37–40

```
38 Инициализирует — : Super(ObjectInitializer)
39 Пустое тело функции.
```

<a id="sym-601492"></a>

## UComputeGraph::UComputeGraph

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 42 · function

```
UComputeGraph::UComputeGraph(FVTableHelper & Helper)
```

AST · строки 42–45

```
43 Инициализирует — : Super(Helper)
44 Пустое тело функции.
```

<a id="sym-601493"></a>

## UComputeGraph::BeginDestroy

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 47 · function

```
void UComputeGraph::BeginDestroy()
```

AST · строки 47–61

```
49 Вызывает Super::BeginDestroy()
51 Ветка препроцессора — #if WITH_EDITORONLY_DATA
53   Перебор — for (FComputeKernelResourceSet& KernelResource : KernelResources)
55     Вызывает KernelResource.CancelCompilation()
60 Вызывает ReleaseRenderProxy(RenderProxy)
```

<a id="sym-601494"></a>

## UComputeGraph::Serialize

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 63 · function

```
void UComputeGraph::Serialize(FArchive & Ar)
```

AST · строки 63–82

```
65 Вызывает Super::Serialize(Ar)
67 Объявляет — int32 NumKernels = 0;
68 Если (Ar.IsSaving())
70   Записывает в NumKernels значение KernelResources.Num()
72 Операция — Ar << NumKernels
73 Если (Ar.IsLoading())
75   Вызывает KernelResources.SetNum(NumKernels)
78 Цикл — for (int32 KernelIndex = 0; KernelIndex < NumKernels; ++KernelIndex)
80   Вызывает KernelResources[KernelIndex].Serialize(Ar)
```

<a id="sym-601495"></a>

## UComputeGraph::PostLoad

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 84 · function

```
void UComputeGraph::PostLoad()
```

AST · строки 84–118

```
86 Вызывает Super::PostLoad()
88 Перебор — for (UComputeDataInterface* DataInterface : DataInterfaces)
90   Если (DataInterface)
92     Вызывает DataInterface->ConditionalPostLoad()
96 Ветка препроцессора — #if WITH_EDITORONLY_DATA
98   Перебор — for (UComputeKernel* Kernel : KernelInvocations)
100     Если (Kernel != nullptr)
102       Вызывает Kernel->ConditionalPostLoad()
106   Перебор — for (FComputeKernelResourceSet& KernelResource : KernelResources)
108     Вызывает KernelResource.ProcessSerializedShaderMaps()
112 Если (!ComputeFramework::IsDeferredCompilation())
115   Объявляет — constexpr bool bSync = true;
116   Вызывает UpdateResources(bSync)
```

<a id="sym-601496"></a>

## ComputeFramework::Private::HashDependenciesForCook

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 127 · function

```
void ComputeFramework::Private::HashDependenciesForCook(FCbFieldViewIterator Args,UE::Cook::FCookDependencyContext & Context)
```

AST · строки 127–163

```
129 Объявляет — FCbFieldViewIterator ArgField(Args);
130 Объявляет — int32 ArgsVersion = -1;
131 Записывает в ArgsVersion значение (ArgField++).AsInt32()
133 Объявляет — bool bValid = ArgsVersion == HashDependenciesForCookArgsVersion;
135 Объявляет — TArray<FName> ShaderFormats;
136 Если (bValid)
138   Записывает в bValid значение LoadFromCompactBinary(ArgField++, ShaderFormats)
141 Объявляет — TArray<FString> ShaderVirtualPaths;
142 Если (bValid)
144   Записывает в bValid значение LoadFromCompactBinary(ArgField++, ShaderVirtualPaths)
147 Если (!bValid)
149   Вызывает Context.LogInvalidated(FString::Printf(TEXT("Failed to serialize UComputeGraph cook dependencies. ArgsVersion %d."), ArgsVersion))
150   Завершает вызов без значения
153 Перебор — for (FName ShaderFormat : ShaderFormats)
155   Объявляет — const EShaderPlatform ShaderPlatform = ShaderFormatToLegacyShaderPlatform(ShaderFormat);
157   Перебор — for (FString const& ShaderVirtualPath : ShaderVirtualPaths)
159     Объявляет — const FSHAHash Hash = GetShaderFileHash(*ShaderVirtualPath, ShaderPlatform);
160     Вызывает Context.Update(&Hash.Hash, sizeof(Hash.Hash))
```

<a id="sym-601497"></a>

## UE_COOK_DEPENDENCY_FUNCTION

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 166 · prototype

```
UE_COOK_DEPENDENCY_FUNCTION(HashComputeGraphDependenciesForCook,ComputeFramework::Private::HashDependenciesForCook)
```

[Одноимённые определения макроса](macros.md#macro-1910)

<a id="sym-601498"></a>

## UComputeGraph::OnCookEvent

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 172 · function

```
void UComputeGraph::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

AST · строки 172–208

```
174 Вызывает Super::OnCookEvent(CookEvent, CookContext)
175 Если (CookEvent == UE::Cook::ECookEvent::PlatformCookDependencies && CookContext.IsCooking())
177   Объявляет — TArray<FName> ShaderFormats;
178   Если (ITargetPlatform const* TargetPlatform = CookContext.GetTargetPlatform())
180     Вызывает TargetPlatform->GetAllTargetedShaderFormats(ShaderFormats)
183   Объявляет — TArray<FString> ShaderVirtualPaths;
184   Вызывает ShaderVirtualPaths.Reserve(DataInterfaces.Num() + 1)
187   Вызывает ShaderVirtualPaths.Add(TEXT("/Plugin/ComputeFramework/Private/ComputeKernel.usf"))
190   Перебор — for (UComputeDataInterface const* DataInterface : DataInterfaces)
192     Если (DataInterface != nullptr)
194       Если (TCHAR const* ShaderVirtualPath = DataInterface->GetShaderVirtualPath())
196         Вызывает ShaderVirtualPaths.Add(ShaderVirtualPath)
201   Объявляет — FCbWriter Writer;
202   Операция — Writer << ComputeFramework::Private::HashDependenciesForCookArgsVersion
203   Операция — Writer << ShaderFormats
204   Операция — Writer << ShaderVirtualPaths
206   Вызывает CookContext.AddLoadBuildDependency(UE::Cook::FCookDependency::Function(UE_COOK_DEPENDENCY_FUNCTION_CALL(HashComputeGraphDependenciesForCook), Writer.Save()))
```

<a id="sym-601499"></a>

## UComputeGraph::ValidateGraph

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 211 · function

```
bool UComputeGraph::ValidateGraph(FString * OutErrors)
```

AST · строки 211–412

```
213 Объявляет — bool bValid = true;
216 Объявляет — TArray<bool, TInlineAllocator<64>> KernelHasExecution;
217 Вызывает KernelHasExecution.SetNumZeroed(KernelInvocations.Num())
218 Перебор — for (FComputeGraphEdge const& Edge : GraphEdges)
220   Если (!KernelInvocations.IsValidIndex(Edge.KernelIndex))
222     Переходит к следующей итерации — continue;
224   Если (DataInterfaces.IsValidIndex(Edge.DataInterfaceIndex) && DataInterfaces[Edge.DataInterfaceIndex] != nullptr && DataInterfaces[Edge.DataInterfaceIndex]->IsExecutionInterface())
227     Если (KernelHasExecution[Edge.KernelIndex])
229       Если (OutErrors && KernelInvocations.IsValidIndex(Edge.KernelIndex) && KernelInvocations[Edge.KernelIndex] && KernelInvocations[Edge.KernelIndex]->KernelSource)
232         Вызывает OutErrors->Appendf(TEXT("Kernel '%s': multiple execution interfaces connected.\n"), *KernelInvocations[Edge.KernelIndex]->KernelSource->EntryPoint)
235       Возвращает false
237     Записывает в KernelHasExecution[Edge.KernelIndex] значение true
240 Цикл — for (int32 KernelIndex = 0; KernelIndex < KernelInvocations.Num(); ++KernelIndex)
242   Если (KernelInvocations[KernelIndex] != nullptr && !KernelHasExecution[KernelIndex])
244     Если (OutErrors && KernelInvocations[KernelIndex]->KernelSource)
246       Вызывает OutErrors->Appendf(TEXT("Kernel '%s': no execution interface (e.g. Dispatch) connected. Bind a pin to a Dispatch interface.\n"), *KernelInvocations[KernelIndex]->KernelSource->EntryPoint)
249     Записывает в bValid значение false
255 Объявляет — TSet<uint64> InputsSeen, OutputsSeen;
256 Перебор — for (FComputeGraphEdge const& Edge : GraphEdges)
258   Объявляет — const uint64 Key = ((uint64)(uint32)Edge.KernelIndex << 32) | (uint32)Edge.KernelBindingIndex;
259   Объявляет — TSet<uint64>& Seen = Edge.bKernelInput ? InputsSeen : OutputsSeen;
260   Объявляет — bool bAlreadyInSet = false;
261   Вызывает Seen.FindOrAdd(Key, &bAlreadyInSet)
262   Если (bAlreadyInSet)
264     Если (OutErrors && KernelInvocations.IsValidIndex(Edge.KernelIndex) && KernelInvocations[Edge.KernelIndex] && KernelInvocations[Edge.KernelIndex]->KernelSource)
267       Вызывает OutErrors->Appendf(TEXT("Kernel '%s': duplicate %s binding at index %d.\n"), *KernelInvocations[Edge.KernelIndex]->KernelSource->EntryPoint, Edge.bKernelInput ? TEXT("input") : TEXT("output"), Edge.KernelBindingIndex)
272     Записывает в bValid значение false
278 Перебор — for (FComputeGraphEdge const& Edge : GraphEdges)
280   Если (!DataInterfaces.IsValidIndex(Edge.DataInterfaceIndex) || !DataInterfaces[Edge.DataInterfaceIndex])
282     Переходит к следующей итерации — continue;
285   Объявляет — TArray<FShaderFunctionDefinition> Functions;
286   Если (Edge.bKernelInput)
288     Вызывает DataInterfaces[Edge.DataInterfaceIndex]->GetSupportedInputs(Functions)
290   Иначе
292     Вызывает DataInterfaces[Edge.DataInterfaceIndex]->GetSupportedOutputs(Functions)
295   Если (!Functions.IsValidIndex(Edge.DataInterfaceBindingIndex))
297     Если (OutErrors)
299       Вызывает OutErrors->Appendf(TEXT("Edge references out-of-range data interface binding index %d (max %d).\n"), Edge.DataInterfaceBindingIndex, Functions.Num() - 1)
302     Записывает в bValid значение false
303     Переходит к следующей итерации — continue;
306   Ветка препроцессора — #if WITH_EDITORONLY_DATA
307     Если (KernelInvocations.IsValidIndex(Edge.KernelIndex) && KernelInvocations[Edge.KernelIndex] && KernelInvocations[Edge.KernelIndex]->KernelSource)
309       Объявляет — TArray<FShaderFunctionDefinition> const& KernelFns = Edge.bKernelInput ? KernelInvocations[Edge.KernelIndex]->KernelSource->ExternalInputs : KernelInvocations[Edge.KernelIndex]->KernelSource->ExternalOutputs;
313       Если (KernelFns.IsValidIndex(Edge.KernelBindingIndex))
315         Объявляет — FShaderFunctionDefinition const& DIFn = Functions[Edge.DataInterfaceBindingIndex];
316         Объявляет — FShaderFunctionDefinition const& KernelFn = KernelFns[Edge.KernelBindingIndex];
318         Объявляет — bool bParamTypesMatch = (DIFn.ParamTypes.Num() == KernelFn.ParamTypes.Num());
319         Цикл — for (int32 ParamIdx = 0; bParamTypesMatch && ParamIdx < DIFn.ParamTypes.Num(); ++ParamIdx)
321           Записывает в bParamTypesMatch значение DIFn.ParamTypes[ParamIdx].TypeDeclaration == KernelFn.ParamTypes[ParamIdx].TypeDeclaration
324         Если (!bParamTypesMatch)
326           Если (OutErrors)
328             Вызывает OutErrors->Appendf(TEXT("Kernel '%s': %s pin %d type mismatch with data interface function '%s'.\n"), *KernelInvocations[Edge.KernelIndex]->KernelSource->EntryPoint, Edge.bKernelInput ? TEXT("input") : TEXT("output"), Edge.KernelBindingIndex, *DIFn.Name)
334           Записывает в bValid значение false
343 Объявляет — const int32 NumKernels = KernelInvocations.Num();
344 Объявляет — TArray<TArray<int32>> Adj;
345 Вызывает Adj.SetNum(NumKernels)
347 Объявляет — TMap<int32, TArray<int32>> DiWriters;
348 Перебор — for (FComputeGraphEdge const& Edge : GraphEdges)
350   Если (!Edge.bKernelInput && KernelInvocations.IsValidIndex(Edge.KernelIndex))
352     Вызывает DiWriters.FindOrAdd(Edge.DataInterfaceIndex).AddUnique(Edge.KernelIndex)
355 Перебор — for (FComputeGraphEdge const& Edge : GraphEdges)
357   Если (Edge.bKernelInput && KernelInvocations.IsValidIndex(Edge.KernelIndex))
359     Если (TArray<int32>* Writers = DiWriters.Find(Edge.DataInterfaceIndex))
361       Перебор — for (int32 WriterKernel : *Writers)
363         Если (WriterKernel != Edge.KernelIndex)
365           Вызывает Adj[WriterKernel].AddUnique(Edge.KernelIndex)
373 Объявляет — TArray<uint8> Color;
374 Вызывает Color.SetNumZeroed(NumKernels)
376 Объявляет — TFunction<void(int32)> Dfs = [&](int32 Node) { Color[Node] = 1; for (int32 Next : Adj[Node]) { if (Color[Next] == 1) { if (OutErrors && KernelInvocations.IsValidIndex(Node) && KernelInvocations[Node] && KernelInvocations[Node]->KernelSource && KernelInvocations.IsValidIndex(Next) && KernelInvocations[Next] && KernelInvocations[Next]->KernelSource) { OutErrors->Appendf(TEXT("Graph cycle detected: kernel '%s' to '%s'.\n"), *KernelInvocations[Node]->KernelSource->EntryPoint, *KernelInvocations[Next]->KernelSource->EntryPoint); } bValid = false; } else if (Color[Next] == 0) { Dfs(Next); } } Color[Node] = 2; };
402 Цикл — for (int32 KernelIndex = 0; KernelIndex < NumKernels; ++KernelIndex)
404   Если (Color[KernelIndex] == 0)
406     Вызывает Dfs(KernelIndex)
411 Возвращает bValid
```

<a id="sym-601500"></a>

## UComputeGraph::ValidateGraph::__anon973e3ea70102

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 377 · function

```
UComputeGraph::ValidateGraph::__anon973e3ea70102(int32 Node)
```

Лямбда AST · строки 377–400

```
376 Захват лямбды — [&]
378 Записывает в Color[Node] значение 1
379 Перебор — for (int32 Next : Adj[Node])
381   Если (Color[Next] == 1)
383     Если (OutErrors && KernelInvocations.IsValidIndex(Node) && KernelInvocations[Node] && KernelInvocations[Node]->KernelSource && KernelInvocations.IsValidIndex(Next) && KernelInvocations[Next] && KernelInvocations[Next]->KernelSource)
388       Вызывает OutErrors->Appendf(TEXT("Graph cycle detected: kernel '%s' to '%s'.\n"), *KernelInvocations[Node]->KernelSource->EntryPoint, *KernelInvocations[Next]->KernelSource->EntryPoint)
392     Записывает в bValid значение false
394   Иначе
394     Если (Color[Next] == 0)
396       Вызывает Dfs(Next)
399 Записывает в Color[Node] значение 2
```

<a id="sym-601501"></a>

## UComputeGraph::ValidateProviders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 414 · function

```
bool UComputeGraph::ValidateProviders(TArray<TObjectPtr<UComputeDataProvider>> const & DataProviders) const
```

AST · строки 414–428

```
416 Если (DataInterfaces.Num() != DataProviders.Num())
418   Возвращает false
420 Цикл — for (int32 Index = 0; Index < DataInterfaces.Num(); ++Index)
422   Если (DataProviders[Index] == nullptr && DataInterfaces[Index] != nullptr)
424     Возвращает false
427 Возвращает true
```

<a id="sym-601502"></a>

## ComputeFramework::Private::BuildPerKernelInputOutputMasks

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 432 · function

```
TMap<int32,UComputeDataProvider::FInputOutputMask> ComputeFramework::Private::BuildPerKernelInputOutputMasks(int32 InDataInterfaceIndex,TArray<FComputeGraphEdge> const & InGraphEdges)
```

AST · строки 432–454

```
435 Объявляет — TMap<int32, UComputeDataProvider::FInputOutputMask> Result;
436 Перебор — for (FComputeGraphEdge const& GraphEdge : InGraphEdges)
438   Если (GraphEdge.DataInterfaceIndex != InDataInterfaceIndex)
440     Переходит к следующей итерации — continue;
443   Объявляет — UComputeDataProvider::FInputOutputMask& Entry = Result.FindOrAdd(GraphEdge.KernelIndex);
444   Если (GraphEdge.bKernelInput)
446     Обновляет Entry.InputMask операцией |= с 1llu << GraphEdge.DataInterfaceBindingIndex
448   Иначе
450     Обновляет Entry.OutputMask операцией |= с 1llu << GraphEdge.DataInterfaceBindingIndex
453 Возвращает Result
```

<a id="sym-601503"></a>

## UComputeGraph::CreateDataProviders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 457 · function

```
void UComputeGraph::CreateDataProviders(int32 InBindingIndex,TObjectPtr<UObject> & InBindingObject,TArray<TObjectPtr<UComputeDataProvider>> & InOutDataProviders) const
```

AST с фрагментами · строки 457–504

```
459 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UComputeGraph::CreateDataProviders)
461 Вызывает InOutDataProviders.SetNumZeroed(DataInterfaces.Num())
463 Если (ensure(Bindings.IsValidIndex(InBindingIndex)) && (!InBindingObject || InBindingObject.IsA(Bindings[InBindingIndex])))
465   Цикл — for (int32 DataInterfaceIndex = 0; DataInterfaceIndex < DataInterfaces.Num(); ++DataInterfaceIndex)
467     Если (ensure(DataInterfaceToBinding.IsValidIndex(DataInterfaceIndex)) && DataInterfaceToBinding[DataInterfaceIndex] == InBindingIndex)
469       Объявляет — UComputeDataProvider* DataProvider = nullptr;
471       Объявляет — UComputeDataInterface const* DataInterface = DataInterfaces[DataInterfaceIndex];
472       Если (DataInterface != nullptr)
475         Объявляет — uint64 InputMask = 0;
476         Объявляет — uint64 OutputMask = 0;
477         Вызывает GetDataInterfaceInputOutputMasks(DataInterfaceIndex, InputMask, OutputMask)
479         Записывает в DataProvider значение DataInterface->CreateDataProvider()
481         Если (DataProvider)
483           Вызывает DataProvider->Initialize(DataInterfaceIndex, DataInterface, InBindingObject, InputMask, OutputMask)
485         Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
491         Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (DataProvider && DataInterface->GetRequiresPerKernelInputOutputMasks())
495         Вызывает DataProvider->InitializePerKernelInputOutputMasks( ComputeFramework::Private::BuildPerKernelInputOutputMasks(DataInterfaceIndex, GraphEdges))
500       Записывает в InOutDataProviders[DataInterfaceIndex] значение DataProvider
```

<a id="sym-601504"></a>

## UComputeGraph::InitializeDataProviders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 506 · function

```
void UComputeGraph::InitializeDataProviders(int32 InBindingIndex,TObjectPtr<UObject> & InBindingObject,TArray<TObjectPtr<UComputeDataProvider>> & InDataProviders) const
```

AST · строки 506–536

```
508 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UComputeGraph::InitializeDataProviders)
510 Если (ensure(Bindings.IsValidIndex(InBindingIndex)) && (!InBindingObject || InBindingObject.IsA(Bindings[InBindingIndex])))
512   Цикл — for (int32 DataInterfaceIndex = 0; DataInterfaceIndex < DataInterfaces.Num(); ++DataInterfaceIndex)
514     Если (ensure(DataInterfaceToBinding.IsValidIndex(DataInterfaceIndex)) && DataInterfaceToBinding[DataInterfaceIndex] == InBindingIndex && ensure(InDataProviders.IsValidIndex(DataInterfaceIndex)) && ensure(InDataProviders[DataInterfaceIndex]))
517       Объявляет — UComputeDataInterface const* DataInterface = DataInterfaces[DataInterfaceIndex];
518       Если (DataInterface != nullptr)
521         Объявляет — uint64 InputMask = 0;
522         Объявляет — uint64 OutputMask = 0;
523         Вызывает GetDataInterfaceInputOutputMasks(DataInterfaceIndex, InputMask, OutputMask)
525         Вызывает InDataProviders[DataInterfaceIndex]->Initialize(DataInterface, InBindingObject, InputMask, InputMask)
527         Если (DataInterface->GetRequiresPerKernelInputOutputMasks())
529           Вызывает InDataProviders[DataInterfaceIndex]->InitializePerKernelInputOutputMasks( ComputeFramework::Private::BuildPerKernelInputOutputMasks(DataInterfaceIndex, GraphEdges))
```

<a id="sym-601505"></a>

## UComputeGraph::UpdateResources

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 553 · function

```
void UComputeGraph::UpdateResources(bool bSync)
```

AST · строки 553–565

```
555 Ветка препроцессора — #if WITH_EDITORONLY_DATA
556   Объявляет — uint32 CompilationFlags = (uint32)EComputeKernelCompilationFlags::ApplyCompletedShaderMapForRendering;
558   Обновляет CompilationFlags операцией |= с bSync ? (uint32)EComputeKernelCompilationFlags::Synchronous : (uint32)EComputeKernelCompilationFlags::None
560   Вызывает CacheResourceShadersForRendering(CompilationFlags)
563 Вызывает ReleaseRenderProxy(RenderProxy)
564 Записывает в RenderProxy значение CreateRenderProxy()
```

<a id="sym-601506"></a>

## UComputeGraph::HasKernelResourcesPendingShaderCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 567 · function

```
bool UComputeGraph::HasKernelResourcesPendingShaderCompilation() const
```

AST · строки 567–570

```
569 Возвращает !KernelResourceIndicesPendingShaderCompilation.IsEmpty()
```

<a id="sym-601507"></a>

## UComputeGraph::GetRenderProxy

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 572 · function

```
FComputeGraphRenderProxy const * UComputeGraph::GetRenderProxy() const
```

AST · строки 572–575

```
574 Возвращает RenderProxy
```

<a id="sym-601508"></a>

## __anon973e3ea70211::GetUniqueDataInterfaceName

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 583 · function

```
FString __anon973e3ea70211::GetUniqueDataInterfaceName(UComputeDataInterface const * InDataInterface,int32 InUniqueIndex)
```

AST · строки 583–587

```
585 Вызывает check(InDataInterface != nullptr && InDataInterface->GetClassName() != nullptr)
586 Возвращает FString::Printf(TEXT("DI%d_%s"), InUniqueIndex, InDataInterface->GetClassName())
```

<a id="sym-601509"></a>

## UComputeGraph::BuildKernelShaderMetadata

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 590 · function

```
FShaderParametersMetadata * UComputeGraph::BuildKernelShaderMetadata(int32 InKernelIndex,FShaderParametersMetadataAllocations & InOutAllocations) const
```

AST · строки 590–627

```
593 Объявляет — TArray<int32> DataInterfaceIndices;
594 Перебор — for (FComputeGraphEdge const& GraphEdge : GraphEdges)
596   Если (GraphEdge.KernelIndex == InKernelIndex)
598     Вызывает DataInterfaceIndices.AddUnique(GraphEdge.DataInterfaceIndex)
603 Объявляет — FShaderParametersMetadataBuilder Builder;
605 Перебор — for (int32 DataInterfaceIndex : DataInterfaceIndices)
607   Объявляет — UComputeDataInterface const* DataInterface = DataInterfaces[DataInterfaceIndex];
608   Если (DataInterface != nullptr)
612     Объявляет — int32 Index = InOutAllocations.Names.Add();
613     Записывает в InOutAllocations.Names[Index] значение GetUniqueDataInterfaceName(DataInterface, DataInterfaceIndex)
614     Объявляет — TCHAR const* NamePtr = *InOutAllocations.Names[Index];
616     Вызывает DataInterface->GetShaderParameters(NamePtr, Builder, InOutAllocations)
621 Объявляет — int32 GraphNameIndex = InOutAllocations.Names.Add();
622 Записывает в InOutAllocations.Names[GraphNameIndex] значение GetName()
623 Объявляет — FShaderParametersMetadata* ShaderParameterMetadata = Builder.Build(FShaderParametersMetadata::EUseCase::ShaderParameterStruct, *InOutAllocations.Names[GraphNameIndex]);
624 Вызывает InOutAllocations.ShaderParameterMetadatas.Add(ShaderParameterMetadata)
626 Возвращает ShaderParameterMetadata
```

<a id="sym-601510"></a>

## UComputeGraph::BuildShaderPermutationVectors

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 629 · function

```
void UComputeGraph::BuildShaderPermutationVectors(TArray<FComputeKernelPermutationVector> & OutShaderPermutationVectors) const
```

AST · строки 629–650

```
631 Если (FApp::CanEverRender())
633   Вызывает OutShaderPermutationVectors.Reset()
634   Вызывает OutShaderPermutationVectors.AddDefaulted(KernelInvocations.Num())
636   Объявляет — TSet<uint64> Found;
637   Перебор — for (FComputeGraphEdge const& GraphEdge : GraphEdges)
639     Если (DataInterfaces[GraphEdge.DataInterfaceIndex] != nullptr)
641       Объявляет — uint64 PackedFoundValue = ((uint64)GraphEdge.DataInterfaceIndex << 32) | (uint64)GraphEdge.KernelIndex;
642       Если (!Found.Find(PackedFoundValue))
644         Вызывает DataInterfaces[GraphEdge.DataInterfaceIndex]->GetPermutations(OutShaderPermutationVectors[GraphEdge.KernelIndex])
645         Вызывает Found.Add(PackedFoundValue)
```

<a id="sym-601511"></a>

## UComputeGraph::CreateRenderProxy

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 652 · function

```
FComputeGraphRenderProxy * UComputeGraph::CreateRenderProxy() const
```

AST · строки 652–766

```
655 Если (!FApp::CanEverRender())
657   Возвращает nullptr
660 Объявляет — FComputeGraphRenderProxy* Proxy = new FComputeGraphRenderProxy;
661 Записывает в Proxy->GraphName значение GetFName()
662 Записывает в Proxy->ShaderParameterMetadataAllocations значение MakeUnique<FShaderParametersMetadataAllocations>()
664 Вызывает BuildShaderPermutationVectors(Proxy->ShaderPermutationVectors)
666 Объявляет — const int32 NumKernels = KernelInvocations.Num();
667 Вызывает Proxy->KernelInvocations.Reserve(NumKernels)
669 Цикл — for (int32 KernelIndex = 0; KernelIndex < NumKernels; ++KernelIndex)
671   Объявляет — UComputeKernel const* Kernel = KernelInvocations[KernelIndex];
672   Объявляет — FComputeKernelResource const* KernelResource = KernelResources[KernelIndex].Get();
674   Если (Kernel != nullptr && KernelResource != nullptr)
676     Объявляет — FComputeGraphRenderProxy::FKernelInvocation& Invocation = Proxy->KernelInvocations.AddDefaulted_GetRef();
678     Записывает в Invocation.KernelName значение Kernel->KernelSource->EntryPoint
679     Записывает в Invocation.KernelGroupSize значение Kernel->KernelSource->GroupSize
680     Записывает в Invocation.KernelResource значение KernelResource
681     Записывает в Invocation.ShaderParameterMetadata значение BuildKernelShaderMetadata(KernelIndex, *Proxy->ShaderParameterMetadataAllocations)
682     Записывает в Invocation.bSupportsUnifiedDispatch значение true
683     Записывает в Invocation.bTriggerRenderCapture значение !!(Kernel->KernelFlags & (int32)EComputeKernelFlags::TriggerRenderCapture)
686     Перебор — for (FComputeGraphEdge const& GraphEdge : GraphEdges)
688       Если (GraphEdge.KernelIndex == KernelIndex)
690         Объявляет — UComputeDataInterface const* DataInterface = DataInterfaces[GraphEdge.DataInterfaceIndex];
691         Если (ensure(DataInterface != nullptr))
693           Если (DataInterface->IsExecutionInterface())
695             Записывает в Invocation.ExecutionProviderIndex значение GraphEdge.DataInterfaceIndex
696             Выходит из ближайшего цикла или switch — break;
710     Если (ensure(DataInterfaceToBinding.IsValidIndex(Invocation.ExecutionProviderIndex)))
712       Объявляет — int32 ExecutionComponentBindingIndex = DataInterfaceToBinding[Invocation.ExecutionProviderIndex];
714       Перебор — for (FComputeGraphEdge const& GraphEdge : GraphEdges)
716         Если (GraphEdge.KernelIndex == KernelIndex)
718           Объявляет — UComputeDataInterface const* DataInterface = DataInterfaces[GraphEdge.DataInterfaceIndex];
719           Если (ensure(DataInterface != nullptr))
721             Объявляет — const int32 DataInterfaceComponentBindingIndex = DataInterfaceToBinding[GraphEdge.DataInterfaceIndex];
722             Объявляет — const bool bIsPrimary = DataInterfaceComponentBindingIndex == ExecutionComponentBindingIndex;
724             Объявляет — const int32 IndexOfIndex = Invocation.BoundProviderIndices.AddUnique(GraphEdge.DataInterfaceIndex);
727             Если (IndexOfIndex == Invocation.BoundProviderIsPrimary.Num())
729               Вызывает Invocation.BoundProviderIsPrimary.Add( bIsPrimary )
733             Если (bIsPrimary)
735               Обновляет Invocation.bSupportsUnifiedDispatch операцией &= с DataInterface->CanSupportUnifiedDispatch()
739             Если (!GraphEdge.bKernelInput)
741               Если (DataInterface->GetRequiresReadback())
743                 Вызывает Invocation.ReadbackProviderIndices.AddUnique(GraphEdge.DataInterfaceIndex)
746               Если (DataInterface->GetRequiresPreSubmitCall())
748                 Вызывает Invocation.PreSubmitProviderIndices.AddUnique(GraphEdge.DataInterfaceIndex)
751               Если (DataInterface->GetRequiresPostSubmitCall())
753                 Вызывает Invocation.PostSubmitProviderIndices.AddUnique(GraphEdge.DataInterfaceIndex)
760       Вызывает check(Invocation.BoundProviderIndices.Num() == Invocation.BoundProviderIsPrimary.Num())
765 Возвращает Proxy
```

<a id="sym-601512"></a>

## UComputeGraph::ReleaseRenderProxy

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 768 · function

```
void UComputeGraph::ReleaseRenderProxy(FComputeGraphRenderProxy * InRenderProxy) const
```

AST · строки 768–778

```
770 Если (InRenderProxy != nullptr)
773   Вызывает ENQUEUE_RENDER_COMMAND(ReleaseRenderProxy)([InRenderProxy](FRHICommandListImmediate& RHICmdList) { delete InRenderProxy; })
```

<a id="sym-601513"></a>

## UComputeGraph::ReleaseRenderProxy::__anon973e3ea70302

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 774 · function

```
UComputeGraph::ReleaseRenderProxy::__anon973e3ea70302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 774–776

```
773 Захват лямбды — [InRenderProxy]
775 Операция — delete InRenderProxy
```

<a id="sym-601514"></a>

## UComputeGraph::GetDataInterfaceInputOutputMasks

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 780 · function

```
void UComputeGraph::GetDataInterfaceInputOutputMasks(int32 InDataInterfaceIndex,uint64 & OutInputMask,uint64 & OutOutputMask) const
```

AST · строки 780–796

```
782 Перебор — for (FComputeGraphEdge const& GraphEdge : GraphEdges)
784   Если (GraphEdge.DataInterfaceIndex == InDataInterfaceIndex)
786     Если (GraphEdge.bKernelInput)
788       Обновляет OutInputMask операцией |= с 1llu << GraphEdge.DataInterfaceBindingIndex
790     Иначе
792       Обновляет OutOutputMask операцией |= с 1llu << GraphEdge.DataInterfaceBindingIndex
```

<a id="sym-601515"></a>

## __anon973e3ea70411::GetFunctionShimHLSL

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 803 · function

```
void __anon973e3ea70411::GetFunctionShimHLSL(FShaderFunctionDefinition const & FnImpl,FShaderFunctionDefinition const & FnWrap,TCHAR const * UID,TCHAR const * WrapNameOverride,TCHAR const * Namespace,FString & InOutHLSL)
```

AST · строки 803–879

```
805 Объявляет — const bool bHasReturnImpl = FnImpl.bHasReturnType;
806 Объявляет — const int32 NumImplParams = FnImpl.ParamTypes.Num();
807 Объявляет — const int32 NumImplInputParams = bHasReturnImpl ? NumImplParams - 1 : NumImplParams;
809 Объявляет — const bool bHasReturnWrap = FnWrap.bHasReturnType;
810 Объявляет — const int32 NumWrapParams = FnWrap.ParamTypes.Num();
812 Объявляет — TStringBuilder<512> StringBuilder;
814 Если (Namespace)
816   Вызывает StringBuilder.Append(TEXT("namespace "))
817   Вызывает StringBuilder.Append(Namespace)
818   Вызывает StringBuilder.Append(TEXT(" { "))
820 Вызывает StringBuilder.Append(bHasReturnWrap ? *FnWrap.ParamTypes[0].TypeDeclaration : TEXT("void"))
821 Вызывает StringBuilder.Append(TEXT(" "))
822 Вызывает StringBuilder.Append(WrapNameOverride ? WrapNameOverride : *FnWrap.Name)
823 Вызывает StringBuilder.Append(TEXT("("))
825 Цикл — for (int32 ParameterIndex = bHasReturnWrap ? 1 : 0; ParameterIndex < NumWrapParams; ++ParameterIndex)
827   Выбор ветви — switch (FnWrap.ParamTypes[ParameterIndex].Modifier)
829     Ветка EShaderParamModifier::In
830       Вызывает StringBuilder.Append(TEXT("in "))
831       Выходит из ближайшего цикла или switch — break;
832     Ветка EShaderParamModifier::Out
833       Вызывает StringBuilder.Append(TEXT("out "))
834       Выходит из ближайшего цикла или switch — break;
835     Ветка EShaderParamModifier::InOut
836       Вызывает StringBuilder.Append(TEXT("inout "))
837       Выходит из ближайшего цикла или switch — break;
838     Ветка default
839       Выходит из ближайшего цикла или switch — break;
842   Вызывает StringBuilder.Append(*FnWrap.ParamTypes[ParameterIndex].TypeDeclaration)
843   Вызывает StringBuilder.Appendf(TEXT(" P%d"), ParameterIndex)
844   Вызывает StringBuilder.Append((ParameterIndex < NumWrapParams - 1) ? TEXT(", ") : TEXT(""))
847 Вызывает StringBuilder.Append(TEXT(") { "))
848 Вызывает StringBuilder.Append(bHasReturnWrap ? TEXT("return ") : TEXT(""))
849 Вызывает StringBuilder.Append(*FnImpl.Name).Append(TEXT("_")).Append(UID)
850 Вызывает StringBuilder.Append(TEXT("("))
856 Объявляет — int32 NumImplInputParamsUsed = 0;
857 Цикл — for (int32 WrapParameterIndex = bHasReturnWrap? 1 : 0; WrapParameterIndex < NumWrapParams; ++WrapParameterIndex)
859   Если (NumImplInputParamsUsed >= NumImplInputParams)
861     Выходит из ближайшего цикла или switch — break;
864   Вызывает StringBuilder.Append((NumImplInputParamsUsed != 0) ? TEXT(", ") : TEXT(""))
865   Вызывает StringBuilder.Appendf(TEXT("P%d"), WrapParameterIndex)
867   Операция — NumImplInputParamsUsed++
870 Вызывает StringBuilder.Append(TEXT(");"))
872 Если (Namespace)
874   Вызывает StringBuilder.Append(TEXT(" }"))
876 Вызывает StringBuilder.Append(TEXT(" }\n"))
878 Обновляет InOutHLSL операцией += с StringBuilder.ToString()
```

<a id="sym-601516"></a>

## __anon973e3ea70411::AddSourcesRecursive

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 882 · function

```
void __anon973e3ea70411::AddSourcesRecursive(TArray<UComputeSource * > const & InSources,TArray<UComputeSource const * > & InOutUniqueSources)
```

AST · строки 882–896

```
884 Перебор — for (UComputeSource const* Source : InSources)
886   Если (Source != nullptr)
888     Если (!InOutUniqueSources.Contains(Source))
890       Вызывает AddSourcesRecursive(Source->AdditionalSources, InOutUniqueSources)
892       Вызывает InOutUniqueSources.AddUnique(Source)
```

<a id="sym-601517"></a>

## __anon973e3ea70411::GatherAdditionalSources

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 899 · function

```
TMap<FString,FString> __anon973e3ea70411::GatherAdditionalSources(TArray<UComputeSource * > const & InSources)
```

AST · строки 899–912

```
901 Объявляет — TMap<FString, FString> Result;
903 Объявляет — TArray<UComputeSource const*> UniqueSources;
904 Вызывает AddSourcesRecursive(InSources, UniqueSources)
906 Перебор — for (UComputeSource const* Source : UniqueSources)
908   Вызывает Result.Add(Source->GetVirtualPath(), Source->GetSource())
911 Возвращает Result
```

<a id="sym-601518"></a>

## UComputeGraph::BuildKernelSource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 915 · function

```
FString UComputeGraph::BuildKernelSource(int32 KernelIndex,UComputeKernelSource const & InKernelSource,TMap<FString,FString> const & InAdditionalSources,FString & OutHashKey,TMap<FString,FString> & OutGeneratedSources,FComputeKernelDefinitionSet & OutDefinitionSet,FComputeKernelPermutationVector & OutPermutationVector) const
```

AST · строки 915–1051

```
924 Объявляет — FString HLSL;
925 Объявляет — FSHA1 HashState;
927 Объявляет — TSet<FString> StructsSeen;
928 Объявляет — TArray<FString> StructDeclarations;
931 Перебор — for (TPair<FString, FString> const& AdditionalSource : InAdditionalSources)
933   Обновляет HLSL операцией += с FString::Printf(TEXT("\n#include \"%s\"\n"), *AdditionalSource.Key)
936   Вызывает HashState.UpdateWithString(*AdditionalSource.Value, AdditionalSource.Value.Len())
940 Записывает в OutDefinitionSet значение InKernelSource.DefinitionsSet
941 Вызывает OutPermutationVector.AddPermutationSet(InKernelSource.PermutationSet)
944 Объявляет — TArray<int32> RelevantEdgeIndices;
945 Объявляет — TArray<int32> DataProviderIndices;
946 Цикл — for (int32 GraphEdgeIndex = 0; GraphEdgeIndex < GraphEdges.Num(); ++GraphEdgeIndex)
948   Если (GraphEdges[GraphEdgeIndex].KernelIndex == KernelIndex)
950     Вызывает RelevantEdgeIndices.Add(GraphEdgeIndex)
951     Вызывает DataProviderIndices.AddUnique(GraphEdges[GraphEdgeIndex].DataInterfaceIndex)
956 Перебор — for (int32 DataProviderIndex : DataProviderIndices)
958   Объявляет — UComputeDataInterface* DataInterface = DataInterfaces[DataProviderIndex];
959   Если (DataInterface != nullptr)
962     Объявляет — FString NamePrefix = GetUniqueDataInterfaceName(DataInterface, DataProviderIndex);
965     Если (TCHAR const* ShaderVirtualPath = DataInterface->GetShaderVirtualPath())
968       Объявляет — FString MagicVirtualPath = FString::Printf(TEXT("/Engine/Generated/DataInterface/%s%s"), *NamePrefix, ShaderVirtualPath);
969       Обновляет HLSL операцией += с FString::Printf(TEXT("\n#include \"%s\"\n"), *MagicVirtualPath)
970       Объявляет — FString DataInterfaceHLSL;
971       Вызывает DataInterface->GetHLSL(DataInterfaceHLSL, NamePrefix)
972       Вызывает OutGeneratedSources.Add(MagicVirtualPath, DataInterfaceHLSL)
974     Иначе
976       Вызывает DataInterface->GetHLSL(HLSL, NamePrefix)
979     Вызывает DataInterface->GetStructDeclarations(StructsSeen, StructDeclarations)
982     Вызывает DataInterface->GetDefines(OutDefinitionSet)
983     Вызывает DataInterface->GetPermutations(OutPermutationVector)
986     Вызывает DataInterface->GetShaderHash(OutHashKey)
991 Перебор — for (int32 GraphEdgeIndex : RelevantEdgeIndices)
993   Объявляет — FComputeGraphEdge const& GraphEdge = GraphEdges[GraphEdgeIndex];
994   Если (DataInterfaces[GraphEdge.DataInterfaceIndex] != nullptr)
996     Объявляет — FString NamePrefix = GetUniqueDataInterfaceName(DataInterfaces[GraphEdge.DataInterfaceIndex], GraphEdge.DataInterfaceIndex);
998     Объявляет — TCHAR const* WrapNameOverride = GraphEdge.BindingFunctionNameOverride.IsEmpty() ? nullptr : *GraphEdge.BindingFunctionNameOverride;
999     Объявляет — TCHAR const* WrapNamespace = GraphEdge.BindingFunctionNamespace.IsEmpty() ? nullptr : *GraphEdge.BindingFunctionNamespace;
1000     Если (GraphEdge.bKernelInput)
1002       Если (ensure(DataInterfaces.IsValidIndex(GraphEdge.DataInterfaceIndex)))
1004         Объявляет — TArray<FShaderFunctionDefinition> DataProviderFunctions;
1005         Вызывает DataInterfaces[GraphEdge.DataInterfaceIndex]->GetSupportedInputs(DataProviderFunctions)
1006         Если (ensure(DataProviderFunctions.IsValidIndex(GraphEdge.DataInterfaceBindingIndex)) && ensure(InKernelSource.ExternalInputs.IsValidIndex(GraphEdge.KernelBindingIndex)))
1008           Объявляет — FShaderFunctionDefinition const& DataProviderFunction = DataProviderFunctions[GraphEdge.DataInterfaceBindingIndex];
1009           Объявляет — FShaderFunctionDefinition const& KernelFunction = InKernelSource.ExternalInputs[GraphEdge.KernelBindingIndex];
1010           Вызывает GetFunctionShimHLSL(DataProviderFunction, KernelFunction, *NamePrefix, WrapNameOverride, WrapNamespace, HLSL)
1014     Иначе
1016       Если (ensure(DataInterfaces.IsValidIndex(GraphEdge.DataInterfaceIndex)))
1018         Объявляет — TArray<FShaderFunctionDefinition> DataProviderFunctions;
1019         Вызывает DataInterfaces[GraphEdge.DataInterfaceIndex]->GetSupportedOutputs(DataProviderFunctions)
1020         Если (ensure(DataProviderFunctions.IsValidIndex(GraphEdge.DataInterfaceBindingIndex)) && ensure(InKernelSource.ExternalOutputs.IsValidIndex(GraphEdge.KernelBindingIndex)))
1022           Объявляет — FShaderFunctionDefinition const& DataProviderFunction = DataProviderFunctions[GraphEdge.DataInterfaceBindingIndex];
1023           Объявляет — FShaderFunctionDefinition const& KernelFunction = InKernelSource.ExternalOutputs[GraphEdge.KernelBindingIndex];
1024           Вызывает GetFunctionShimHLSL(DataProviderFunction, KernelFunction, *NamePrefix, WrapNameOverride, WrapNamespace, HLSL)
1032 Обновляет HLSL операцией += с InKernelSource.GetSource()
1034 Объявляет — FString Declaration;
1035 Перебор — for (const FString& StructDeclaration : StructDeclarations)
1037   Обновляет Declaration операцией += с StructDeclaration
1040 Записывает в HLSL значение Declaration + HLSL
1043 Вызывает HashState.UpdateWithString(*HLSL, HLSL.Len())
1045 Вызывает HashState.Finalize().AppendString(OutHashKey)
1048 Вызывает GetShaderFileHash(TEXT("/Plugin/ComputeFramework/Private/ComputeKernel.usf"), EShaderPlatform::SP_PCD3D_SM5).AppendString(OutHashKey)
1050 Возвращает HLSL
```

<a id="sym-601519"></a>

## UComputeGraph::CacheCookedResourceShadersForRendering

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 1053 · function

```
bool UComputeGraph::CacheCookedResourceShadersForRendering()
```

AST · строки 1053–1072

```
1055 Цикл — for (int32 KernelIndex = 0; KernelIndex < KernelInvocations.Num(); ++KernelIndex)
1057   Объявляет — UComputeKernel const* Kernel = KernelInvocations[KernelIndex];
1058   Если (Kernel == nullptr || Kernel->KernelSource == nullptr)
1061     Переходит к следующей итерации — continue;
1063   Если (KernelResources.IsValidIndex(KernelIndex) && KernelResources[KernelIndex].CacheInlineShaders())
1066     Переходит к следующей итерации — continue;
1069   Возвращает false
1071 Возвращает true
```

<a id="sym-601520"></a>

## UComputeGraph::CacheResourceShadersForRendering

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 1074 · function

```
void UComputeGraph::CacheResourceShadersForRendering(uint32 CompilationFlags)
```

AST · строки 1074–1145

```
1077 Если (!FApp::CanEverRender())
1079   Завершает вызов без значения
1087 Если (GetPackage()->HasAnyPackageFlags(PKG_Cooked) && CacheCookedResourceShadersForRendering())
1089   Завершает вызов без значения
1092 Вызывает KernelResources.SetNum(KernelInvocations.Num())
1094 Вызывает KernelResourceIndicesPendingShaderCompilation.Reset()
1095 Цикл — for (int32 KernelIndex = 0; KernelIndex < KernelInvocations.Num(); ++KernelIndex)
1097   Вызывает KernelResourceIndicesPendingShaderCompilation.Add(KernelIndex)
1100 Цикл — for (int32 KernelIndex = 0; KernelIndex < KernelInvocations.Num(); ++KernelIndex)
1102   Объявляет — UComputeKernel* Kernel = KernelInvocations[KernelIndex];
1103   Если (Kernel == nullptr || Kernel->KernelSource == nullptr)
1105     Вызывает KernelResources[KernelIndex].Reset()
1106     Переходит к следующей итерации — continue;
1109   Объявляет — TMap<FString, FString> AdditionalSources = GatherAdditionalSources(Kernel->KernelSource->AdditionalSources);
1111   Объявляет — FString ShaderHashKey;
1112   Объявляет — TMap<FString, FString> GeneratedSources;
1113   Объявляет — TSharedPtr<FComputeKernelDefinitionSet> ShaderDefinitionSet = MakeShared<FComputeKernelDefinitionSet>();
1114   Объявляет — TSharedPtr<FComputeKernelPermutationVector> ShaderPermutationVector = MakeShared<FComputeKernelPermutationVector>();
1115   Объявляет — TUniquePtr<FShaderParametersMetadataAllocations> ShaderParameterMetadataAllocations = MakeUnique<FShaderParametersMetadataAllocations>();
1117   Объявляет — FString ShaderEntryPoint = Kernel->KernelSource->EntryPoint;
1118   Объявляет — FString ShaderFriendlyName = GetOuter()->GetName() / GetFName().GetPlainNameString() / ShaderEntryPoint;
1119   Объявляет — FString ShaderSource = BuildKernelSource(KernelIndex, *Kernel->KernelSource, AdditionalSources, ShaderHashKey, GeneratedSources, *ShaderDefinitionSet, *ShaderPermutationVector);
1120   Объявляет — FShaderParametersMetadata* ShaderParameterMetadata = BuildKernelShaderMetadata(KernelIndex, *ShaderParameterMetadataAllocations);
1122   Объявляет — const ERHIFeatureLevel::Type CacheFeatureLevel = GMaxRHIFeatureLevel;
1123   Объявляет — const EShaderPlatform ShaderPlatform = GShaderPlatformForFeatureLevel[CacheFeatureLevel];
1124   Объявляет — FComputeKernelResource* KernelResource = KernelResources[KernelIndex].GetOrCreate();
1127   Вызывает KernelResource->SetupResource( CacheFeatureLevel, ShaderFriendlyName, ShaderEntryPoint, ShaderHashKey, ShaderSource, AdditionalSources, GeneratedSources, ShaderDefinitionSet, ShaderPermutationVector, ShaderParameterMetadataAllocations, ShaderParameterMetadata, GetOutermost()->GetFName())
1141   Вызывает KernelResource->OnCompilationComplete().BindUObject(this, &UComputeGraph::ShaderCompileCompletionCallback)
1143   Вызывает CacheShadersForResource(ShaderPlatform, nullptr, CompilationFlags, KernelResource)
```

<a id="sym-601521"></a>

## UComputeGraph::CacheShadersForResource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 1147 · function

```
void UComputeGraph::CacheShadersForResource(EShaderPlatform ShaderPlatform,const ITargetPlatform * TargetPlatform,uint32 CompilationFlags,FComputeKernelResource * KernelResource)
```

AST · строки 1147–1187

```
1153 Объявляет — const bool bIsDefault = (KernelResource->GetKernelFlags() & uint32(EComputeKernelFlags::IsDefaultKernel)) != 0;
1154 Если (bIsDefault)
1156   Обновляет CompilationFlags операцией |= с uint32(EComputeKernelCompilationFlags::Synchronous)
1159 Объявляет — const bool bIsSuccess = KernelResource->CacheShaders( ShaderPlatform, TargetPlatform, CompilationFlags & uint32(EComputeKernelCompilationFlags::ApplyCompletedShaderMapForRendering), CompilationFlags & uint32(EComputeKernelCompilationFlags::Synchronous) );
1166 Если (!bIsSuccess)
1168   Если (bIsDefault)
1170     Вызывает UE_LOGF( LogComputeFramework, Fatal, "Failed to compile default FComputeKernelResource [%ls] for platform [%ls]!", *KernelResource->GetFriendlyName(), *LegacyShaderPlatformToShaderFormat(ShaderPlatform).ToString() )
1179   Вызывает UE_LOGF( LogComputeFramework, Warning, "Failed to compile FComputeKernelResource [%ls] for platform [%ls].", *KernelResource->GetFriendlyName(), *LegacyShaderPlatformToShaderFormat(ShaderPlatform).ToString() )
```

<a id="sym-601522"></a>

## UComputeGraph::ShaderCompileCompletionCallback

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 1189 · function

```
void UComputeGraph::ShaderCompileCompletionCallback(FComputeKernelResource const * KernelResource)
```

AST · строки 1189–1200

```
1192 Цикл — for (int32 KernelIndex = 0; KernelIndex < KernelResources.Num(); ++KernelIndex)
1194   Если (KernelResource == KernelResources[KernelIndex].Get())
1196     Вызывает OnKernelCompilationComplete(KernelIndex, KernelResource->GetCompilationResults())
1197     Вызывает KernelResourceIndicesPendingShaderCompilation.Remove(KernelIndex)
```

<a id="sym-601523"></a>

## UComputeGraph::BeginCacheForCookedPlatformData

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 1202 · function

```
void UComputeGraph::BeginCacheForCookedPlatformData(ITargetPlatform const * TargetPlatform)
```

AST · строки 1202–1263

```
1204 Объявляет — TArray<FName> ShaderFormats;
1205 Вызывает TargetPlatform->GetAllTargetedShaderFormats(ShaderFormats)
1207 Вызывает KernelResources.SetNum(KernelInvocations.Num())
1209 Цикл — for (int32 KernelIndex = 0; KernelIndex < KernelInvocations.Num(); ++KernelIndex)
1211   Объявляет — TArray< TUniquePtr<FComputeKernelResource> >& Resources = KernelResources[KernelIndex].CachedKernelResourcesForCooking.FindOrAdd(TargetPlatform);
1212   Вызывает Resources.Reset()
1214   Объявляет — UComputeKernelSource* KernelSource = KernelInvocations[KernelIndex] != nullptr ? KernelInvocations[KernelIndex]->KernelSource : nullptr;
1215   Если (KernelSource == nullptr)
1217     Переходит к следующей итерации — continue;
1220   Если (ShaderFormats.Num() > 0)
1222     Объявляет — TMap<FString, FString> AdditionalSources = GatherAdditionalSources(KernelInvocations[KernelIndex]->KernelSource->AdditionalSources);
1224     Объявляет — FString ShaderHashKey;
1225     Объявляет — TMap<FString, FString> GeneratedSources;
1226     Объявляет — TSharedPtr<FComputeKernelDefinitionSet> ShaderDefinitionSet = MakeShared<FComputeKernelDefinitionSet>();
1227     Объявляет — TSharedPtr<FComputeKernelPermutationVector> ShaderPermutationVector = MakeShared<FComputeKernelPermutationVector>();
1229     Объявляет — FString ShaderEntryPoint = KernelSource->EntryPoint;
1230     Объявляет — FString ShaderFriendlyName = GetOuter()->GetName() + TEXT("_") + ShaderEntryPoint;
1231     Объявляет — FString ShaderSource = BuildKernelSource(KernelIndex, *KernelSource, AdditionalSources, ShaderHashKey, GeneratedSources, *ShaderDefinitionSet, *ShaderPermutationVector);
1233     Цикл — for (int32 ShaderFormatIndex = 0; ShaderFormatIndex < ShaderFormats.Num(); ++ShaderFormatIndex)
1235       Объявляет — TUniquePtr<FShaderParametersMetadataAllocations> ShaderParameterMetadataAllocations = MakeUnique<FShaderParametersMetadataAllocations>();
1236       Объявляет — FShaderParametersMetadata* ShaderParameterMetadata = BuildKernelShaderMetadata(KernelIndex, *ShaderParameterMetadataAllocations);
1238       Объявляет — const EShaderPlatform ShaderPlatform = ShaderFormatToLegacyShaderPlatform(ShaderFormats[ShaderFormatIndex]);
1239       Объявляет — const ERHIFeatureLevel::Type TargetFeatureLevel = GetMaxSupportedFeatureLevel(ShaderPlatform);
1241       Объявляет — TUniquePtr<FComputeKernelResource> KernelResource = MakeUnique<FComputeKernelResource>();
1242       Вызывает KernelResource->SetupResource( TargetFeatureLevel, ShaderFriendlyName, ShaderEntryPoint, ShaderHashKey, ShaderSource, AdditionalSources, GeneratedSources, ShaderDefinitionSet, ShaderPermutationVector, ShaderParameterMetadataAllocations, ShaderParameterMetadata, GetOutermost()->GetFName())
1256       Объявляет — const uint32 CompilationFlags = uint32(EComputeKernelCompilationFlags::Synchronous);
1257       Вызывает CacheShadersForResource(ShaderPlatform, TargetPlatform, CompilationFlags, KernelResource.Get())
1259       Вызывает Resources.Add(MoveTemp(KernelResource))
```

<a id="sym-601524"></a>

## UComputeGraph::IsCachedCookedPlatformDataLoaded

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 1265 · function

```
bool UComputeGraph::IsCachedCookedPlatformDataLoaded(ITargetPlatform const * TargetPlatform)
```

AST · строки 1265–1299

```
1267 Объявляет — TArray<FName> ShaderFormats;
1268 Вызывает TargetPlatform->GetAllTargetedShaderFormats(ShaderFormats)
1269 Если (ShaderFormats.Num() == 0)
1272   Возвращает true
1275 Цикл — for (int32 KernelIndex = 0; KernelIndex < KernelInvocations.Num(); ++KernelIndex)
1277   Объявляет — UComputeKernelSource* KernelSource = KernelInvocations[KernelIndex] != nullptr ? KernelInvocations[KernelIndex]->KernelSource : nullptr;
1278   Если (KernelSource == nullptr)
1280     Переходит к следующей итерации — continue;
1283   Объявляет — TArray< TUniquePtr<FComputeKernelResource> >* Resources = KernelResources[KernelIndex].CachedKernelResourcesForCooking.Find(TargetPlatform);
1284   Если (Resources == nullptr)
1286     Возвращает false
1289   Цикл — for (int32 ResourceIndex = 0; ResourceIndex < Resources->Num(); ++ResourceIndex)
1291     Если (!(*Resources)[ResourceIndex]->IsCompilationFinished())
1293       Возвращает false
1298 Возвращает true
```

<a id="sym-601525"></a>

## UComputeGraph::ClearCachedCookedPlatformData

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 1301 · function

```
void UComputeGraph::ClearCachedCookedPlatformData(ITargetPlatform const * TargetPlatform)
```

AST · строки 1301–1307

```
1303 Цикл — for (int32 KernelIndex = 0; KernelIndex < KernelInvocations.Num(); ++KernelIndex)
1305   Вызывает KernelResources[KernelIndex].CachedKernelResourcesForCooking.Remove(TargetPlatform)
```

<a id="sym-601526"></a>

## UComputeGraph::ClearAllCachedCookedPlatformData

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 1309 · function

```
void UComputeGraph::ClearAllCachedCookedPlatformData()
```

Передаёт управление KernelResources.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1309–1312

```
1311 Вызывает KernelResources.Reset()
```

<a id="sym-601527"></a>

## UComputeGraph::FComputeKernelResourceSet::Reset

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 1316 · function

```
void UComputeGraph::FComputeKernelResourceSet::Reset()
```

Границы Ctags · строки 1316–1334

```
1318 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1319   Цикл — for (int32 FeatureLevel = 0; FeatureLevel < ERHIFeatureLevel::Num; ++FeatureLevel)
1321     Если (KernelResourcesByFeatureLevel[FeatureLevel].IsValid())
1323       Вызывает KernelResourcesByFeatureLevel[FeatureLevel]->Invalidate()
1324       Записывает в KernelResourcesByFeatureLevel[FeatureLevel] значение nullptr
1327   Ветка препроцессора — #else
1328     Если (KernelResource.IsValid())
1330       Вызывает KernelResource->Invalidate()
1331       Записывает в KernelResource значение nullptr
```

<a id="sym-601528"></a>

## UComputeGraph::FComputeKernelResourceSet::Get

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 1336 · function

```
FComputeKernelResource const * UComputeGraph::FComputeKernelResourceSet::Get() const
```

Границы Ctags · строки 1336–1344

```
1338 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1339   Объявляет — ERHIFeatureLevel::Type CacheFeatureLevel = GMaxRHIFeatureLevel;
1340   Возвращает KernelResourcesByFeatureLevel[CacheFeatureLevel].Get()
1341   Ветка препроцессора — #else
1342     Возвращает KernelResource.Get()
```

<a id="sym-601529"></a>

## UComputeGraph::FComputeKernelResourceSet::GetOrCreate

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 1346 · function

```
FComputeKernelResource * UComputeGraph::FComputeKernelResourceSet::GetOrCreate()
```

Границы Ctags · строки 1346–1362

```
1348 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1349   Объявляет — ERHIFeatureLevel::Type CacheFeatureLevel = GMaxRHIFeatureLevel;
1350   Если (!KernelResourcesByFeatureLevel[CacheFeatureLevel].IsValid())
1352     Записывает в KernelResourcesByFeatureLevel[CacheFeatureLevel] значение MakeUnique<FComputeKernelResource>()
1354   Возвращает KernelResourcesByFeatureLevel[CacheFeatureLevel].Get()
1355   Ветка препроцессора — #else
1356     Если (!KernelResource.IsValid())
1358       Записывает в KernelResource значение MakeUnique<FComputeKernelResource>()
1360     Возвращает KernelResource.Get()
```

<a id="sym-601530"></a>

## UComputeGraph::FComputeKernelResourceSet::Serialize

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 1364 · function

```
void UComputeGraph::FComputeKernelResourceSet::Serialize(FArchive & Ar)
```

Границы Ctags с фрагментами · строки 1364–1433

```
1366 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1367   Если (Ar.IsSaving())
1369     Объявляет — int32 NumResourcesToSave = 0;
1370     Объявляет — const TArray< TUniquePtr<FComputeKernelResource> >* ResourcesToSavePtr = nullptr;
1372     Если (Ar.IsCooking())
1374       Записывает в ResourcesToSavePtr значение CachedKernelResourcesForCooking.Find(Ar.CookingTarget())
1375       Если (ResourcesToSavePtr != nullptr)
1377         Записывает в NumResourcesToSave значение ResourcesToSavePtr->Num()
1381     Операция — Ar << NumResourcesToSave
1383     Если (ResourcesToSavePtr != nullptr)
1385       Цикл — for (int32 ResourceIndex = 0; ResourceIndex < ResourcesToSavePtr->Num(); ++ResourceIndex)
1387         Вызывает (*ResourcesToSavePtr)[ResourceIndex]->SerializeShaderMap(Ar)
1393 Если (Ar.IsLoading())
1395   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1396     Объявляет — const bool HasEditorData = !Ar.IsFilterEditorOnly();
1397     Если (HasEditorData)
1399       Объявляет — int32 NumLoadedResources = 0;
1400       Операция — Ar << NumLoadedResources
1401       Цикл — for (int32 i = 0; i < NumLoadedResources; i++)
1403         Объявляет — TUniquePtr<FComputeKernelResource> LoadedResource = MakeUnique<FComputeKernelResource>();
1404         Вызывает LoadedResource->SerializeShaderMap(Ar)
1405         Вызывает LoadedKernelResources.Add(MoveTemp(LoadedResource))
1408     Фрагмент с неоднозначным синтаксисом — else
1411   Объявляет — int32 NumLoadedResources = 0;
1412   Операция — Ar << NumLoadedResources
1413   Цикл — for (int32 ResourceIndex = 0; ResourceIndex < NumLoadedResources; ++ResourceIndex)
1415     Объявляет — TUniquePtr<FComputeKernelResource> Resource = MakeUnique<FComputeKernelResource>();
1416     Вызывает Resource->SerializeShaderMap(Ar)
1418     Объявляет — FComputeKernelShaderMap* ShaderMap = Resource->GetGameThreadShaderMap();
1419     Если (ShaderMap != nullptr)
1421       Если (GMaxRHIShaderPlatform == ShaderMap->GetShaderPlatform())
1423         Ветка препроцессора — #if WITH_EDITORONLY_DATA
1424           Записывает в KernelResourcesByFeatureLevel[GMaxRHIFeatureLevel] значение MoveTemp(Resource)
1425           Ветка препроцессора — #else
1426             Записывает в KernelResource значение MoveTemp(Resource)
```

<a id="sym-601531"></a>

## UComputeGraph::FComputeKernelResourceSet::ProcessSerializedShaderMaps

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 1435 · function

```
void UComputeGraph::FComputeKernelResourceSet::ProcessSerializedShaderMaps()
```

Границы Ctags · строки 1435–1459

```
1437 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1438   Перебор — for (TUniquePtr<FComputeKernelResource>& LoadedResource : LoadedKernelResources)
1440     Объявляет — FComputeKernelShaderMap* LoadedShaderMap = LoadedResource->GetGameThreadShaderMap();
1441     Если (LoadedShaderMap && LoadedShaderMap->GetShaderPlatform() == GMaxRHIShaderPlatform)
1443       Объявляет — ERHIFeatureLevel::Type LoadedFeatureLevel = LoadedShaderMap->GetShaderMapId().FeatureLevel;
1444       Если (!KernelResourcesByFeatureLevel[LoadedFeatureLevel].IsValid())
1446         Записывает в KernelResourcesByFeatureLevel[LoadedFeatureLevel] значение MakeUnique<FComputeKernelResource>()
1449       Вызывает KernelResourcesByFeatureLevel[LoadedFeatureLevel]->SetInlineShaderMap(LoadedShaderMap)
1451     Иначе
1453       Вызывает LoadedResource->DiscardShaderMap()
1457   Вызывает LoadedKernelResources.Reset()
```

<a id="sym-601532"></a>

## UComputeGraph::FComputeKernelResourceSet::CacheInlineShaders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 1461 · function

```
bool UComputeGraph::FComputeKernelResourceSet::CacheInlineShaders()
```

Границы Ctags · строки 1461–1472

```
1463 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1464   Объявляет — const ERHIFeatureLevel::Type CacheFeatureLevel = GMaxRHIFeatureLevel;
1465   Если (FComputeKernelResource* KernelResource = KernelResourcesByFeatureLevel[CacheFeatureLevel].Get())
1467     Объявляет — const EShaderPlatform ShaderPlatform = GShaderPlatformForFeatureLevel[CacheFeatureLevel];
1468     Возвращает KernelResource->CacheInlineShaders(ShaderPlatform)
1471 Возвращает false
```

<a id="sym-601533"></a>

## UComputeGraph::FComputeKernelResourceSet::CancelCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraph.cpp, строка 1475 · function

```
void UComputeGraph::FComputeKernelResourceSet::CancelCompilation()
```

Границы Ctags · строки 1475–1484

```
1477 Цикл — for (int32 FeatureLevel = 0; FeatureLevel < ERHIFeatureLevel::Num; ++FeatureLevel)
1479   Если (KernelResourcesByFeatureLevel[FeatureLevel].IsValid())
1481     Вызывает KernelResourcesByFeatureLevel[FeatureLevel]->CancelCompilation()
```

<a id="sym-601534"></a>

## FComputeGraphBuilder::AddKernel

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphBuilder.cpp, строка 14 · function

```
FKernelHandle FComputeGraphBuilder::AddKernel(UComputeKernelSource * Source,FName Name)
```

AST · строки 14–25

```
16 Если (!Source)
18   Возвращает FKernelHandle{}
21 Объявляет — FKernelEntry& Entry = KernelEntries.AddDefaulted_GetRef();
22 Записывает в Entry.Source значение Source
23 Записывает в Entry.Name значение Name
24 Возвращает FKernelHandle{ KernelEntries.Num() - 1 }
```

<a id="sym-601535"></a>

## FComputeGraphBuilder::AddDataInterface

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphBuilder.cpp, строка 27 · function

```
FInterfaceHandle FComputeGraphBuilder::AddDataInterface(UComputeDataInterface * Interface,UClass * BindingClass,FName Name)
```

AST · строки 27–39

```
29 Если (!Interface || !BindingClass)
31   Возвращает FInterfaceHandle{}
34 Объявляет — FInterfaceEntry& Entry = InterfaceEntries.AddDefaulted_GetRef();
35 Записывает в Entry.Interface значение Interface
36 Записывает в Entry.BindingClass значение BindingClass
37 Записывает в Entry.Name значение Name
38 Возвращает FInterfaceHandle{ InterfaceEntries.Num() - 1 }
```

<a id="sym-601536"></a>

## FComputeGraphBuilder::ConnectInput

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphBuilder.cpp, строка 41 · function

```
void FComputeGraphBuilder::ConnectInput(FKernelHandle Kernel,FStringView KernelFn,FInterfaceHandle Interface,FStringView InterfaceFn)
```

AST · строки 41–52

```
43 Если (!KernelEntries.IsValidIndex(Kernel.Index) || !InterfaceEntries.IsValidIndex(Interface.Index) || KernelFn.IsEmpty() || InterfaceFn.IsEmpty())
45   Завершает вызов без значения
48 Объявляет — FPinEntry& Pin = KernelEntries[Kernel.Index].Inputs.AddDefaulted_GetRef();
49 Записывает в Pin.KernelFunctionName значение KernelFn
50 Записывает в Pin.InterfaceIndex значение Interface.Index
51 Записывает в Pin.InterfaceFunctionName значение InterfaceFn
```

<a id="sym-601537"></a>

## FComputeGraphBuilder::ConnectOutput

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphBuilder.cpp, строка 54 · function

```
void FComputeGraphBuilder::ConnectOutput(FKernelHandle Kernel,FStringView KernelFn,FInterfaceHandle Interface,FStringView InterfaceFn)
```

AST · строки 54–65

```
56 Если (!KernelEntries.IsValidIndex(Kernel.Index) || !InterfaceEntries.IsValidIndex(Interface.Index) || KernelFn.IsEmpty() || InterfaceFn.IsEmpty())
58   Завершает вызов без значения
61 Объявляет — FPinEntry& Pin = KernelEntries[Kernel.Index].Outputs.AddDefaulted_GetRef();
62 Записывает в Pin.KernelFunctionName значение KernelFn
63 Записывает в Pin.InterfaceIndex значение Interface.Index
64 Записывает в Pin.InterfaceFunctionName значение InterfaceFn
```

<a id="sym-601538"></a>

## FComputeGraphBuilder::Build

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphBuilder.cpp, строка 67 · function

```
void FComputeGraphBuilder::Build(UComputeGraph & OutGraph,UObject & Outer) const
```

AST · строки 67–156

```
69 Вызывает OutGraph.KernelInvocations.Reset()
70 Вызывает OutGraph.DataInterfaces.Reset()
71 Вызывает OutGraph.GraphEdges.Reset()
72 Вызывает OutGraph.Bindings.Reset()
73 Вызывает OutGraph.DataInterfaceToBinding.Reset()
76 Объявляет — TMap<UClass*, int32> BindingClassToIndex;
77 Перебор — for (FInterfaceEntry const& Entry : InterfaceEntries)
79   Если (!BindingClassToIndex.Contains(Entry.BindingClass))
81     Вызывает BindingClassToIndex.Add(Entry.BindingClass, OutGraph.Bindings.Add(Entry.BindingClass))
86 Перебор — for (FInterfaceEntry const& Entry : InterfaceEntries)
88   Вызывает OutGraph.DataInterfaces.Add(Entry.Interface)
89   Вызывает OutGraph.DataInterfaceToBinding.Add(BindingClassToIndex[Entry.BindingClass])
93 Перебор — for (FKernelEntry const& KernelEntry : KernelEntries)
95   Объявляет — UComputeKernel* Kernel = NewObject<UComputeKernel>(&Outer);
96   Записывает в Kernel->KernelSource значение KernelEntry.Source
97   Объявляет — const int32 KernelIndex = OutGraph.KernelInvocations.Add(Kernel);
99   Объявляет — auto AddConnection = [&](FPinEntry const& Pin, bool const bInput) { if (!OutGraph.DataInterfaces.IsValidIndex(Pin.InterfaceIndex)) { return; } TArray<FShaderFunctionDefinition> Functions; if (bInput) { OutGraph.DataInterfaces[Pin.InterfaceIndex]->GetSupportedInputs(Functions); } else { OutGraph.DataInterfaces[Pin.InterfaceIndex]->GetSupportedOutputs(Functions); } const int32 FunctionIndex = Functions.IndexOfByPredicate([&Pin](FShaderFunctionDefinition const& Def) { return Def.Name == Pin.InterfaceFunctionName; }); if (FunctionIndex == INDEX_NONE) { return; } if (bInput) { Kernel->KernelSource->ExternalInputs.Add_GetRef(Functions[FunctionIndex]).SetName(Pin.KernelFunctionName); } else { Kernel->KernelSource->ExternalOutputs.Add_GetRef(Functions[FunctionIndex]).SetName(Pin.KernelFunctionName); } const int32 KernelBindingIndex = Algo::CountIf(OutGraph.GraphEdges, [KernelIndex, bInput](FComputeGraphEdge const& Edge) { return Edge.KernelIndex == KernelIndex && Edge.bKernelInput == bInput; }); FComputeGraphEdge& Edge = OutGraph.GraphEdges.AddDefaulted_GetRef(); Edge.KernelIndex = KernelIndex; Edge.KernelBindingIndex = KernelBindingIndex; Edge.DataInterfaceIndex = Pin.InterfaceIndex; Edge.DataInterfaceBindingIndex = FunctionIndex; Edge.bKernelInput = bInput; };
144   Вызывает Kernel->KernelSource->ExternalInputs.Reset()
145   Перебор — for (FPinEntry const& Pin : KernelEntry.Inputs)
147     Вызывает AddConnection(Pin, true)
150   Вызывает Kernel->KernelSource->ExternalOutputs.Reset()
151   Перебор — for (FPinEntry const& Pin : KernelEntry.Outputs)
153     Вызывает AddConnection(Pin, false)
```

<a id="sym-601539"></a>

## FComputeGraphBuilder::Build::__anon2f0ee96e0102

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphBuilder.cpp, строка 100 · function

```
FComputeGraphBuilder::Build::__anon2f0ee96e0102(FPinEntry const& Pin, bool const bInput)
```

Лямбда AST · строки 100–142

```
99 Захват лямбды — [&]
101 Если (!OutGraph.DataInterfaces.IsValidIndex(Pin.InterfaceIndex))
103   Завершает вызов без значения
106 Объявляет — TArray<FShaderFunctionDefinition> Functions;
107 Если (bInput)
109   Вызывает OutGraph.DataInterfaces[Pin.InterfaceIndex]->GetSupportedInputs(Functions)
111 Иначе
113   Вызывает OutGraph.DataInterfaces[Pin.InterfaceIndex]->GetSupportedOutputs(Functions)
116 Объявляет — const int32 FunctionIndex = Functions.IndexOfByPredicate([&Pin](FShaderFunctionDefinition const& Def) { return Def.Name == Pin.InterfaceFunctionName; });
117 Если (FunctionIndex == INDEX_NONE)
119   Завершает вызов без значения
122 Если (bInput)
124   Вызывает Kernel->KernelSource->ExternalInputs.Add_GetRef(Functions[FunctionIndex]).SetName(Pin.KernelFunctionName)
126 Иначе
128   Вызывает Kernel->KernelSource->ExternalOutputs.Add_GetRef(Functions[FunctionIndex]).SetName(Pin.KernelFunctionName)
131 Объявляет — const int32 KernelBindingIndex = Algo::CountIf(OutGraph.GraphEdges, [KernelIndex, bInput](FComputeGraphEdge const& Edge) { return Edge.KernelIndex == KernelIndex && Edge.bKernelInput == bInput; });
136 Объявляет — FComputeGraphEdge& Edge = OutGraph.GraphEdges.AddDefaulted_GetRef();
137 Записывает в Edge.KernelIndex значение KernelIndex
138 Записывает в Edge.KernelBindingIndex значение KernelBindingIndex
139 Записывает в Edge.DataInterfaceIndex значение Pin.InterfaceIndex
140 Записывает в Edge.DataInterfaceBindingIndex значение FunctionIndex
141 Записывает в Edge.bKernelInput значение bInput
```

<a id="sym-601540"></a>

## FComputeGraphBuilder::Build::__anon2f0ee96e0102::__anon2f0ee96e0202

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphBuilder.cpp, строка 116 · function

```
FComputeGraphBuilder::Build::__anon2f0ee96e0102::__anon2f0ee96e0202(FShaderFunctionDefinition const& Def)
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [&Pin]
116 Возвращает Def.Name == Pin.InterfaceFunctionName
```

<a id="sym-601541"></a>

## FComputeGraphBuilder::Build::__anon2f0ee96e0102::__anon2f0ee96e0302

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphBuilder.cpp, строка 132 · function

```
FComputeGraphBuilder::Build::__anon2f0ee96e0102::__anon2f0ee96e0302(FComputeGraphEdge const& Edge)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [KernelIndex, bInput]
133 Возвращает Edge.KernelIndex == KernelIndex && Edge.bKernelInput == bInput
```

<a id="sym-601542"></a>

## UComputeGraphComponent::UComputeGraphComponent

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphComponent.cpp, строка 15 · function

```
UComputeGraphComponent::UComputeGraphComponent()
```

AST · строки 15–22

```
17 Записывает в PrimaryComponentTick.bCanEverTick значение true
21 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение false
```

<a id="sym-601543"></a>

## UComputeGraphComponent::OnRegister

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphComponent.cpp, строка 24 · function

```
void UComputeGraphComponent::OnRegister()
```

AST · строки 24–36

```
26 Вызывает Super::OnRegister()
28 Если (ComputeGraph != nullptr)
30   Объявляет — const int32 NumBindingObjects = ComputeGraph->GetNumBindingObjects();
31   Цикл — for (int32 BindingObjectIndex = 0; BindingObjectIndex < NumBindingObjects; ++BindingObjectIndex)
33     Вызывает ComputeGraphInstance.CreateDataProviders(ComputeGraph, BindingObjectIndex, GetBindingObject(BindingObjectIndex))
```

<a id="sym-601544"></a>

## UComputeGraphComponent::OnUnregister

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphComponent.cpp, строка 38 · function

```
void UComputeGraphComponent::OnUnregister()
```

AST · строки 38–43

```
40 Вызывает ComputeGraphInstance.DestroyDataProviders()
42 Вызывает Super::OnUnregister()
```

<a id="sym-601545"></a>

## UComputeGraphComponent::InitializeProvider_Implementation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphComponent.cpp, строка 45 · function

```
void UComputeGraphComponent::InitializeProvider_Implementation(int32 InDataInterfaceIndex,UObject * InOutDataProvider)
```

AST · строки 45–70

```
47 Если (InDataInterfaceIndex < 0)
49   Завершает вызов без значения
52 Объявляет — UComputeDataProvider* Provider = Cast<UComputeDataProvider>(InOutDataProvider);
53 Если (Provider == nullptr)
55   Завершает вызов без значения
58 Если (!DataProviderTemplates.IsValidIndex(InDataInterfaceIndex))
60   Вызывает DataProviderTemplates.SetNum(InDataInterfaceIndex + 1)
62 Если (DataProviderTemplates[InDataInterfaceIndex] == nullptr)
64   Записывает в DataProviderTemplates[InDataInterfaceIndex] значение DuplicateObject<UComputeDataProvider>(Provider, this)
66 Иначе
66   Если (DataProviderTemplates[InDataInterfaceIndex]->GetClass() == Provider->GetClass())
68     Вызывает UEngine::CopyPropertiesForUnrelatedObjects(DataProviderTemplates[InDataInterfaceIndex], Provider)
```

<a id="sym-601546"></a>

## UComputeGraphComponent::GetBindingObject_Implementation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphComponent.cpp, строка 72 · function

```
UObject * UComputeGraphComponent::GetBindingObject_Implementation(int32 InBindingIndex)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 72–76

```
75 Возвращает this
```

<a id="sym-601547"></a>

## UComputeGraphComponent::QueueExecute

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphComponent.cpp, строка 78 · function

```
void UComputeGraphComponent::QueueExecute()
```

AST · строки 78–84

```
80 Если (ComputeGraph != nullptr)
82   Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-601548"></a>

## UComputeGraphComponent::SendRenderDynamicData_Concurrent

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphComponent.cpp, строка 86 · function

```
void UComputeGraphComponent::SendRenderDynamicData_Concurrent()
```

AST · строки 86–91

```
88 Вызывает Super::SendRenderDynamicData_Concurrent()
90 Вызывает ComputeGraphInstance.EnqueueWork(ComputeGraph, GetScene(), ComputeTaskExecutionGroup::EndOfFrameUpdate, GetOwner()->GetFName(), FSimpleDelegate(), this)
```

<a id="sym-601549"></a>

## UComputeGraphComponent::DestroyRenderState_Concurrent

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphComponent.cpp, строка 93 · function

```
void UComputeGraphComponent::DestroyRenderState_Concurrent()
```

AST · строки 93–98

```
95 Вызывает Super::DestroyRenderState_Concurrent()
97 Вызывает ComputeFramework::AbortWork(GetScene(), this)
```

<a id="sym-601550"></a>

## FComputeGraphInstance::CreateDataProviders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphInstance.cpp, строка 17 · function

```
void FComputeGraphInstance::CreateDataProviders(UComputeGraph * InComputeGraph,int32 InBindingIndex,TObjectPtr<UObject> InBindingObject)
```

AST · строки 17–23

```
19 Если (InComputeGraph != nullptr)
21   Вызывает InComputeGraph->CreateDataProviders(InBindingIndex, InBindingObject, DataProviders)
```

<a id="sym-601551"></a>

## FComputeGraphInstance::InitializeDataProviders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphInstance.cpp, строка 25 · function

```
void FComputeGraphInstance::InitializeDataProviders(UComputeGraph * InComputeGraph,int32 InBindingIndex,TObjectPtr<UObject> InBindingObject)
```

AST · строки 25–31

```
27 Если (InComputeGraph != nullptr)
29   Вызывает InComputeGraph->InitializeDataProviders(InBindingIndex, InBindingObject, DataProviders)
```

<a id="sym-601552"></a>

## FComputeGraphInstance::ResetDataProviders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphInstance.cpp, строка 33 · function

```
void FComputeGraphInstance::ResetDataProviders()
```

AST · строки 33–42

```
35 Перебор — for (UComputeDataProvider* DataProvider : DataProviders)
37   Если (DataProvider)
39     Вызывает DataProvider->Reset()
```

<a id="sym-601553"></a>

## FComputeGraphInstance::DestroyDataProviders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphInstance.cpp, строка 44 · function

```
void FComputeGraphInstance::DestroyDataProviders()
```

Передаёт управление DataProviders.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает DataProviders.Reset()
```

<a id="sym-601554"></a>

## FComputeGraphInstance::EnqueueWork

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphInstance.cpp, строка 49 · function

```
bool FComputeGraphInstance::EnqueueWork(UComputeGraph * InComputeGraph,FSceneInterface const * InScene,FName InExecutionGroupName,FName InOwnerName,FSimpleDelegate InFallbackDelegate,UObject * InOwnerPointer,uint8 InGraphSortPriorityOffset,TArray<TPromise<FComputeFrameworkKernelTiming>> InKernelTimingPromises)
```

AST с фрагментами · строки 49–134

```
62 Если (InComputeGraph == nullptr || InScene == nullptr)
64   Возвращает false
67 Если (!ComputeFramework::IsEnabled() || FComputeFrameworkModule::GetComputeSystem() == nullptr)
69   Возвращает false
73 Если (!InComputeGraph->ValidateProviders(DataProviders))
75   Возвращает false
79 Объявляет — FComputeGraphTaskWorker* ComputeGraphWorker = FComputeFrameworkModule::GetComputeSystem()->GetComputeWorker(InScene);
80 Если (!ensure(ComputeGraphWorker))
82   Возвращает false
85 Объявляет — FComputeGraphRenderProxy const* GraphRenderProxy = InComputeGraph->GetRenderProxy();
86 Если (GraphRenderProxy == nullptr)
90   Вызывает ensure(ComputeFramework::IsDeferredCompilation())
92   Вызывает InComputeGraph->UpdateResources()
93   Возвращает false
96 Объявляет — TArray<FComputeDataProviderRenderProxy*> DataProviderRenderProxies;
97 Перебор — for (UComputeDataProvider* DataProvider : DataProviders)
101   Объявляет — FComputeDataProviderRenderProxy* ProviderProxy = DataProvider != nullptr ? DataProvider->GetRenderProxy() : nullptr;
102   Вызывает DataProviderRenderProxies.Add(ProviderProxy)
105 Ветка препроцессора — #if HAS_GPU_STATS
108   Если (GIsAutomationTesting)
110     Перебор — for (TPromise<FComputeFrameworkKernelTiming>& Promise : InKernelTimingPromises)
112       Вызывает Promise.SetValue(FComputeFrameworkKernelTiming{})
114     Вызывает InKernelTimingPromises.Reset()
118 Вызывает ENQUEUE_RENDER_COMMAND(ComputeFrameworkEnqueueExecutionCommand)( [ComputeGraphWorker, InExecutionGroupName, InOwnerName, SortPriority = InGraphSortPriorityOffset + GraphSortPriority, GraphRenderProxy, MovedDataProviderRenderProxies = MoveTemp(DataProviderRenderProxies), InFallbackDelegate, InOwnerPointer, bEnableRenderCaptures=this->bEnableRenderCaptures #if HAS_GPU_STATS , MovedKernelTimingPromises = MoveTemp(InKernelTimingPromises) #endif ](FRHICommandListImmediate& RHICmdList) mutable { // Compute graph scheduler will take ownership of the provider proxies. ComputeGraphWorker->Enqueue(InExecutionGroupName, InOwnerName, SortPriority, GraphRenderProxy, MovedDataProviderRenderProxies, InFallbackDelegate, bEnableRenderCaptures #if HAS_GPU_STATS , MoveTemp(MovedKernelTimingPromises) #endif , InOwnerPointer); })
133 Возвращает true
```

<a id="sym-601555"></a>

## FComputeGraphInstance::EnqueueWork::__anon5f2722dc0102

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphInstance.cpp, строка 124 · function

```
FComputeGraphInstance::EnqueueWork::__anon5f2722dc0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST с фрагментами · строки 124–131

```
119 Захват лямбды — [ComputeGraphWorker, InExecutionGroupName, InOwnerName, SortPriority = InGraphSortPriorityOffset + GraphSortPriority, GraphRenderProxy, MovedDataProviderRenderProxies = MoveTemp(DataProviderRenderProxies), InFallbackDelegate, InOwnerPointer, bEnableRenderCaptures=this->bEnableRenderCaptures #if HAS_GPU_STATS , MovedKernelTimingPromises = MoveTemp(InKernelTimingPromises) #endif ]
126 Вызывает ComputeGraphWorker->Enqueue(InExecutionGroupName, InOwnerName, SortPriority, GraphRenderProxy, MovedDataProviderRenderProxies, InFallbackDelegate, bEnableRenderCaptures #if HAS_GPU_STATS , MoveTemp(MovedKernelTimingPromises) #endif , InOwnerPointer)
```

<a id="sym-601556"></a>

## FComputeFrameworkGPUStat::FComputeFrameworkGPUStat

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphWorker.cpp, строка 31 · function

```
FComputeFrameworkGPUStat::FComputeFrameworkGPUStat(TPromise<FComputeFrameworkKernelTiming> && InPromise)
```

AST · строки 31–36

```
32 Инициализирует — : FGPUStat(TEXT("ComputeKernel"), TEXT("Compute Kernel"), /*DrawStatsCategory=*/nullptr) , Promise(MoveTemp(InPromise))
35 Записывает в bEmitToEngineStats значение false
```

<a id="sym-601557"></a>

## FComputeFrameworkGPUStat::OnTimingResults

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphWorker.cpp, строка 38 · function

```
EOnTimingResultsAction FComputeFrameworkGPUStat::OnTimingResults(UE::RHI::GPUProfiler::FQueue Queue,double BusyMs,double,double)
```

AST · строки 38–49

```
42 Если (Queue.GPU == 0)
44   Вызывает Promise.SetValue(FComputeFrameworkKernelTiming{ BusyMs })
48 Возвращает EOnTimingResultsAction::Delete
```

<a id="sym-601558"></a>

## FComputeGraphTaskWorker::Enqueue

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphWorker.cpp, строка 71 · function

```
void FComputeGraphTaskWorker::Enqueue(FName InExecutionGroupName,FName InOwnerName,uint8 InGraphSortPriority,FComputeGraphRenderProxy const * InGraphRenderProxy,TArray<FComputeDataProviderRenderProxy * > InDataProviderRenderProxies,FSimpleDelegate InFallbackDelegate,bool bInEnableRenderCaptures,TArray<TPromise<FComputeFrameworkKernelTiming>> InKernelTimingPromises,const UObject * InOwnerPointer)
```

AST · строки 71–95

```
84 Объявляет — FGraphInvocation& GraphInvocation = GraphInvocationsPerGroup.FindOrAdd(InExecutionGroupName).AddDefaulted_GetRef();
85 Записывает в GraphInvocation.OwnerName значение InOwnerName
86 Записывает в GraphInvocation.OwnerPointer значение InOwnerPointer
87 Записывает в GraphInvocation.GraphSortPriority значение InGraphSortPriority
88 Записывает в GraphInvocation.GraphRenderProxy значение InGraphRenderProxy
89 Записывает в GraphInvocation.DataProviderRenderProxies значение MoveTemp(InDataProviderRenderProxies)
90 Записывает в GraphInvocation.FallbackDelegate значение InFallbackDelegate
91 Записывает в GraphInvocation.bEnableRenderCaptures значение bInEnableRenderCaptures
92 Ветка препроцессора — #if HAS_GPU_STATS
93   Записывает в GraphInvocation.KernelTimingPromises значение MoveTemp(InKernelTimingPromises)
```

<a id="sym-601559"></a>

## FComputeGraphTaskWorker::Abort

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphWorker.cpp, строка 97 · function

```
void FComputeGraphTaskWorker::Abort(const UObject * InOwnerPointer)
```

AST · строки 97–131

```
99 Перебор — for (auto& Pair : GraphInvocationsPerGroup)
101   Объявляет — TArray<FGraphInvocation>& Invocations = Pair.Value;
103   Цикл — for (int32 Index = Invocations.Num() - 1; Index >= 0; Index--)
105     Если (Invocations[Index].OwnerPointer == InOwnerPointer)
107       Ветка препроцессора — #if HAS_GPU_STATS
108         Вызывает Invocations[Index].SendNullKernelTimings()
111       Вызывает Invocations.RemoveAt(Index, 1, EAllowShrinking::No)
```

<a id="sym-601560"></a>

## FComputeGraphTaskWorker::HasWork

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphWorker.cpp, строка 133 · function

```
bool FComputeGraphTaskWorker::HasWork(FName InExecutionGroupName) const
```

AST · строки 133–143

```
136 Если (!ActiveAsyncReadbacks.IsEmpty() && InExecutionGroupName == ComputeTaskExecutionGroup::EndOfFrameUpdate)
138   Возвращает true
141 Объявляет — TArray<FGraphInvocation> const* GraphInvocations = GraphInvocationsPerGroup.Find(InExecutionGroupName);
142 Возвращает GraphInvocations != nullptr && GraphInvocations->Num()
```

<a id="sym-601561"></a>

## FComputeGraphTaskWorker::SubmitWork

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphWorker.cpp, строка 145 · function

```
void FComputeGraphTaskWorker::SubmitWork(FComputeContext & Context)
```

AST · строки 145–453

```
147 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ComputeFramework::ExecuteBatches)
148 Вызывает RDG_EVENT_SCOPE_STAT(Context.GraphBuilder, ComputeFramework_ExecuteBatches, "ComputeFramework::ExecuteBatches")
150 Объявляет — FRDGBuilder& GraphBuilder = Context.GraphBuilder;
152 Объявляет — const bool bCaptureAllWork = GTriggerGPUCaptureDispatches > 0;
153 Объявляет — RenderCaptureInterface::FScopedCapture RenderCapture(bCaptureAllWork, GraphBuilder, TEXT("FComputeGraphTaskWorker::SubmitWork"));
154 Записывает в GTriggerGPUCaptureDispatches значение FMath::Max(GTriggerGPUCaptureDispatches - 1, 0)
157 Если (Context.ExecutionGroupName == ComputeTaskExecutionGroup::EndOfFrameUpdate)
159   Вызывает UpdateReadbacks()
162 Объявляет — TArray<FGraphInvocation> const* FoundGraphInvocations = GraphInvocationsPerGroup.Find(Context.ExecutionGroupName);
163 Если (!FoundGraphInvocations || FoundGraphInvocations->Num() == 0)
165   Завершает вызов без значения
169 Вызывает SubmitDescs.Reset()
170 Вызывает Shaders.Reset()
173 Вызывает FSkeletalMeshUpdater::WaitForStage(GraphBuilder, ESkeletalMeshUpdateStage::MeshDeformer)
175 Объявляет — FRDGExternalAccessQueue ExternalAccessQueue;
177 Объявляет — TArray<FGraphInvocation> const& GraphInvocations = *FoundGraphInvocations;
178 Цикл — for (int32 GraphIndex = 0; GraphIndex < GraphInvocations.Num(); ++GraphIndex)
180   Объявляет — FGraphInvocation const& GraphInvocation = GraphInvocations[GraphIndex];
181   Объявляет — FComputeGraphRenderProxy const* GraphRenderProxy = GraphInvocation.GraphRenderProxy;
182   Объявляет — const int32 NumKernels = GraphRenderProxy->KernelInvocations.Num();
184   Объявляет — const int32 BaseSubmitDescIndex = SubmitDescs.Num();
185   Вызывает SubmitDescs.Reserve(BaseSubmitDescIndex + NumKernels)
186   Объявляет — const int32 BaseShaderIndex = Shaders.Num();
190   Объявляет — bool bIsValid = true;
191   Цикл — for (int32 KernelIndex = 0; bIsValid && KernelIndex < NumKernels; ++KernelIndex)
193     Объявляет — FSubmitDescription& SubmitDesc = SubmitDescs.AddZeroed_GetRef();
194     Записывает в SubmitDesc.GraphIndex значение GraphIndex
195     Записывает в SubmitDesc.KernelIndex значение KernelIndex
196     Записывает в SubmitDesc.GraphSortPriority значение GraphInvocation.GraphSortPriority
197     Записывает в SubmitDesc.ShaderIndex значение Shaders.Num()
199     Объявляет — FComputeGraphRenderProxy::FKernelInvocation const& KernelInvocation = GraphRenderProxy->KernelInvocations[KernelIndex];
200     Записывает в SubmitDesc.bTriggerRenderCapture значение GraphInvocation.bEnableRenderCaptures && KernelInvocation.bTriggerRenderCapture
203     Вызывает PermutationIds.Reset()
204     Вызывает ThreadCounts.Reset()
206     Объявляет — const int32 NumSubInvocations = GraphInvocation.DataProviderRenderProxies[KernelInvocation.ExecutionProviderIndex]->GetDispatchThreadCount(ThreadCounts);
211     Объявляет — TArray<FShaderParametersMetadata::FMember> const& ParamMembers = KernelInvocation.ShaderParameterMetadata->GetMembers();
213     Объявляет — FComputeDataProviderRenderProxy::FPermutationData PermutationData{ NumSubInvocations, GraphRenderProxy->ShaderPermutationVectors[KernelIndex], MoveTemp(PermutationIds) };
214     Вызывает PermutationData.PermutationIds.SetNumZeroed(NumSubInvocations)
216     Цикл — for (int32 MemberIndex = 0; bIsValid && MemberIndex < ParamMembers.Num(); ++MemberIndex)
218       Объявляет — FShaderParametersMetadata::FMember const& Member = ParamMembers[MemberIndex];
219       Если (ensure(Member.GetBaseType() == EUniformBufferBaseType::UBMT_NESTED_STRUCT))
221         Объявляет — const int32 DataProviderIndex = KernelInvocation.BoundProviderIndices[MemberIndex];
222         Объявляет — FComputeDataProviderRenderProxy* DataProvider = GraphInvocation.DataProviderRenderProxies[DataProviderIndex];
223         Если (ensure(DataProvider != nullptr))
225           Объявляет — FComputeDataProviderRenderProxy::FValidationData ValidationData{ NumSubInvocations, (int32)Member.GetStructMetadata()->GetSize() };
226           Обновляет bIsValid операцией &= с DataProvider->IsValid(ValidationData)
228           Если (!bIsValid)
230             Переходит к следующей итерации — continue;
233           Вызывает DataProvider->GatherPermutations(PermutationData)
239     Цикл — for (int32 SubInvocationIndex = 0; bIsValid && SubInvocationIndex < NumSubInvocations; ++SubInvocationIndex)
241       Объявляет — TShaderRef<FComputeKernelShader> Shader = KernelInvocation.KernelResource->GetShader(PermutationData.PermutationIds[SubInvocationIndex]);
242       Обновляет bIsValid операцией &= с Shader.IsValid()
243       Вызывает Shaders.Add(Shader)
247     Если (bIsValid && KernelInvocation.bSupportsUnifiedDispatch && NumSubInvocations > 1)
249       Объявляет — bool bSupportsUnifiedDispatch = true;
250       Цикл — for (int32 SubInvocationIndex = 1; bSupportsUnifiedDispatch && SubInvocationIndex < NumSubInvocations; ++SubInvocationIndex)
252         Обновляет bSupportsUnifiedDispatch операцией &= с Shaders[SubmitDesc.ShaderIndex + SubInvocationIndex] == Shaders[SubmitDesc.ShaderIndex]
255       Если (bSupportsUnifiedDispatch)
257         Записывает в SubmitDesc.bIsUnified значение true
258         Вызывает Shaders.SetNum(SubmitDesc.ShaderIndex + 1, EAllowShrinking::No)
263     Записывает в PermutationIds значение MoveTemp(PermutationData.PermutationIds)
267   Если (!bIsValid)
269     Вызывает SubmitDescs.SetNum(BaseSubmitDescIndex, EAllowShrinking::No)
270     Вызывает Shaders.SetNum(BaseShaderIndex, EAllowShrinking::No)
272     Ветка препроцессора — #if HAS_GPU_STATS
273       Вызывает GraphInvocation.SendNullKernelTimings()
276     Вызывает GraphInvocation.FallbackDelegate.ExecuteIfBound()
277     Переходит к следующей итерации — continue;
281   Объявляет — FComputeDataProviderRenderProxy::FAllocationData AllocationData { NumKernels, ExternalAccessQueue };
282   Цикл — for (int32 DataProviderIndex = 0; DataProviderIndex < GraphInvocation.DataProviderRenderProxies.Num(); ++DataProviderIndex)
284     Объявляет — FComputeDataProviderRenderProxy* DataProvider = GraphInvocation.DataProviderRenderProxies[DataProviderIndex];
285     Если (DataProvider != nullptr)
287       Вызывает DataProvider->AllocateResources(GraphBuilder, AllocationData)
292 Если (CVarComputeFrameworkSortSubmit.GetValueOnRenderThread() != 0)
295   Вызывает Algo::Sort(SubmitDescs, [](const FSubmitDescription& LHS, const FSubmitDescription& RHS) { return LHS.PackedSortKey < RHS.PackedSortKey; })
298 Перебор — for (FSubmitDescription const& SubmitDesc : SubmitDescs)
300   Объявляет — const int32 GraphIndex = SubmitDesc.GraphIndex;
301   Объявляет — FGraphInvocation const& GraphInvocation = GraphInvocations[GraphIndex];
302   Объявляет — FComputeGraphRenderProxy const* GraphRenderProxy = GraphInvocation.GraphRenderProxy;
304   Объявляет — const int32 KernelIndex = SubmitDesc.KernelIndex;
305   Объявляет — FComputeGraphRenderProxy::FKernelInvocation const& KernelInvocation = GraphRenderProxy->KernelInvocations[KernelIndex];
307   Объявляет — RenderCaptureInterface::FScopedCapture SubmitRenderCapture(SubmitDesc.bTriggerRenderCapture && !bCaptureAllWork, GraphBuilder, TEXT("FComputeGraphTaskWorker::SubmitWork::SubmitDesc"));
313   Ветка препроцессора — #if HAS_GPU_STATS
315     Объявляет — UE::RHI::GPUProfiler::FGPUStat* KernelGPUStat = nullptr;
316     Если (GraphInvocation.KernelTimingPromises.IsValidIndex(KernelIndex))
318       Записывает в KernelGPUStat значение new FComputeFrameworkGPUStat(MoveTemp(GraphInvocation.KernelTimingPromises[KernelIndex]))
320     Объявляет — const ERDGScopeFlags KernelScopeFlags = KernelGPUStat ? ERDGScopeFlags::Stat : ERDGScopeFlags::None;
322     Ветка препроцессора — #if WITH_RHI_BREADCRUMBS_FULL
323       Вызывает RDG_EVENT_SCOPE_IMPL(GraphBuilder, true, KernelScopeFlags, KernelGPUStat, TEXT("ComputeKernel"), RDG_SCOPE_ARGS("%s:%s:%s", *GraphInvocation.OwnerName.ToString(), *GraphRenderProxy->GraphName.ToString(), *KernelInvocation.KernelName))
324       Ветка препроцессора — #else
325         Вызывает RDG_EVENT_SCOPE_IMPL(GraphBuilder, true, KernelScopeFlags, KernelGPUStat, TEXT("ComputeKernel"), nullptr)
327     Ветка препроцессора — #else
328       Вызывает RDG_EVENT_SCOPE(GraphBuilder, "%s:%s:%s", *GraphInvocation.OwnerName.ToString(), *GraphRenderProxy->GraphName.ToString(), *KernelInvocation.KernelName)
331   Записывает в Context.GraphKernelIndex значение KernelIndex
334   Перебор — for (int32 DataProviderIndex : KernelInvocation.PreSubmitProviderIndices)
336     Если (FComputeDataProviderRenderProxy* DataProviderProxy = GraphInvocation.DataProviderRenderProxies[DataProviderIndex])
338       Вызывает DataProviderProxy->PreSubmit(Context)
343   Вызывает ThreadCounts.Reset()
344   Объявляет — int32 NumSubInvocations = GraphInvocation.DataProviderRenderProxies[KernelInvocation.ExecutionProviderIndex]->GetDispatchThreadCount(ThreadCounts);
346   Объявляет — bool bIsUnifiedDispatch = SubmitDesc.bIsUnified;
347   Если (bIsUnifiedDispatch)
349     Цикл — for (int32 SubInvocationIndex = 1; SubInvocationIndex < NumSubInvocations; ++SubInvocationIndex)
351       Обновляет ThreadCounts[0].X операцией += с ThreadCounts[SubInvocationIndex].X
353     Вызывает ThreadCounts.SetNum(1)
354     Записывает в NumSubInvocations значение 1
358   Объявляет — TStridedView<FComputeKernelShader::FParameters> ParameterArray = GraphBuilder.AllocParameters<FComputeKernelShader::FParameters>(KernelInvocation.ShaderParameterMetadata, NumSubInvocations);
359   Объявляет — FComputeDataProviderRenderProxy::FDispatchData DispatchData{ KernelIndex, NumSubInvocations, bIsUnifiedDispatch, 0, 0, ParameterArray.GetStride(), reinterpret_cast<uint8*>(&ParameterArray[0]) };
364   Объявляет — TArray<FShaderParametersMetadata::FMember> const& ParamMembers = KernelInvocation.ShaderParameterMetadata->GetMembers();
365   Цикл — for (int32 MemberIndex = 0; MemberIndex < ParamMembers.Num(); ++MemberIndex)
367     Объявляет — FShaderParametersMetadata::FMember const& Member = ParamMembers[MemberIndex];
368     Если (ensure(Member.GetBaseType() == EUniformBufferBaseType::UBMT_NESTED_STRUCT))
370       Объявляет — const int32 DataProviderIndex = KernelInvocation.BoundProviderIndices[MemberIndex];
371       Объявляет — FComputeDataProviderRenderProxy* DataProvider = GraphInvocation.DataProviderRenderProxies[DataProviderIndex];
372       Если (ensure(DataProvider != nullptr))
377         Записывает в DispatchData.bUnifiedDispatch значение KernelInvocation.BoundProviderIsPrimary[MemberIndex]? bIsUnifiedDispatch : true
378         Записывает в DispatchData.ParameterStructSize значение Member.GetStructMetadata()->GetSize()
379         Записывает в DispatchData.ParameterBufferOffset значение Member.GetOffset()
380         Вызывает DataProvider->GatherDispatchData(DispatchData)
386   Цикл — for (int32 SubInvocationIndex = 0; SubInvocationIndex < NumSubInvocations; ++SubInvocationIndex)
388     Объявляет — TShaderRef<FComputeKernelShader> Shader = Shaders[SubmitDesc.ShaderIndex + SubInvocationIndex];
389     Объявляет — FIntVector GroupCount = FComputeShaderUtils::GetGroupCount(ThreadCounts[SubInvocationIndex], KernelInvocation.KernelGroupSize);
391     Записывает в GroupCount значение FComputeShaderUtils::GetGroupCountWrapped(GroupCount.X)
393     Вызывает FComputeShaderUtils::AddPass( GraphBuilder, {}, ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, Shader, KernelInvocation.ShaderParameterMetadata, &ParameterArray[SubInvocationIndex], GroupCount )
405   Перебор — for (int32 DataProviderIndex : KernelInvocation.PostSubmitProviderIndices)
407     Если (FComputeDataProviderRenderProxy* DataProviderProxy = GraphInvocation.DataProviderRenderProxies[DataProviderIndex])
409       Вызывает DataProviderProxy->PostSubmit(Context)
413   Записывает в Context.GraphKernelIndex значение INDEX_NONE
416   Перебор — for (int32 DataProviderIndex : KernelInvocation.ReadbackProviderIndices)
418     Если (FComputeDataProviderRenderProxy* DataProviderProxy = GraphInvocation.DataProviderRenderProxies[DataProviderIndex])
420       Вызывает ReadbackDatas.Reset()
421       Вызывает DataProviderProxy->GetReadbackData(ReadbackDatas)
423       Перебор — for (const FComputeDataProviderRenderProxy::FReadbackData& ReadbackData : ReadbackDatas)
425         Если (!ReadbackData.Buffer || ReadbackData.NumBytes == 0 || !ReadbackData.ReadbackCallback_RenderThread)
427           Переходит к следующей итерации — continue;
430         Объявляет — FRHIGPUBufferReadback* ReadbackRequest = new FRHIGPUBufferReadback(TEXT("ComputeFrameworkBuffer"));
431         Вызывает check(ReadbackRequest)
433         Объявляет — FAsyncReadback& Readback = ActiveAsyncReadbacks.Emplace_GetRef();
434         Записывает в Readback.Readback значение ReadbackRequest
435         Записывает в Readback.NumBytes значение ReadbackData.NumBytes
436         Записывает в Readback.OwnerPointer значение GraphInvocation.OwnerPointer
437         Записывает в Readback.OnDataAvailable значение *ReadbackData.ReadbackCallback_RenderThread
439         Вызывает AddEnqueueCopyPass(GraphBuilder, Readback.Readback, ReadbackData.Buffer, Readback.NumBytes)
445 Вызывает ExternalAccessQueue.Submit(GraphBuilder)
448 Вызывает GraphBuilder.AddPostExecuteCallback( [this, ExecutionGroupName=Context.ExecutionGroupName] { GraphInvocationsPerGroup.FindChecked(ExecutionGroupName).Reset(); })
```

<a id="sym-601562"></a>

## FComputeGraphTaskWorker::SubmitWork::__anonc69c42a10102

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphWorker.cpp, строка 295 · function

```
FComputeGraphTaskWorker::SubmitWork::__anonc69c42a10102(const FSubmitDescription& LHS, const FSubmitDescription& RHS)
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — []
295 Возвращает LHS.PackedSortKey < RHS.PackedSortKey
```

<a id="sym-601563"></a>

## FComputeGraphTaskWorker::SubmitWork::__anonc69c42a10202

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphWorker.cpp, строка 450 · function

```
FComputeGraphTaskWorker::SubmitWork::__anonc69c42a10202
```

Лямбда AST · строки 450–452

```
449 Захват лямбды — [this, ExecutionGroupName=Context.ExecutionGroupName]
451 Вызывает GraphInvocationsPerGroup.FindChecked(ExecutionGroupName).Reset()
```

<a id="sym-601564"></a>

## FComputeGraphTaskWorker::UpdateReadbacks

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphWorker.cpp, строка 455 · function

```
void FComputeGraphTaskWorker::UpdateReadbacks()
```

AST · строки 455–476

```
457 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ComputeFramework::UpdateReadbacks)
459 Цикл — for (int I = ActiveAsyncReadbacks.Num() - 1; I >= 0; --I)
461   Объявляет — FRHIGPUBufferReadback* Request = ActiveAsyncReadbacks[I].Readback;
462   Объявляет — const uint32 NumBytes = ActiveAsyncReadbacks[I].NumBytes;
464   Если (ensure(Request) && Request->IsReady())
466     Объявляет — void* ReadbackData = Request->Lock(NumBytes);
468     Если (ensure(ReadbackData))
470       Вызывает ActiveAsyncReadbacks[I].OnDataAvailable(ReadbackData, NumBytes)
473     Вызывает ActiveAsyncReadbacks.RemoveAtSwap(I)
```

<a id="sym-601565"></a>

## FComputeGraphTaskWorker::FGraphInvocation::SendNullKernelTimings

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphWorker.cpp, строка 479 · function

```
void FComputeGraphTaskWorker::FGraphInvocation::SendNullKernelTimings() const
```

Границы Ctags · строки 479–487

```
481 Перебор — for (TPromise<FComputeFrameworkKernelTiming>& Promise : KernelTimingPromises)
483   Вызывает Promise.SetValue(FComputeFrameworkKernelTiming{})
486 Вызывает KernelTimingPromises.Reset()
```

<a id="sym-601566"></a>

## FComputeGraphTaskWorker::FGraphInvocation::~FGraphInvocation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphWorker.cpp, строка 490 · function

```
FComputeGraphTaskWorker::FGraphInvocation::~FGraphInvocation()
```

Границы Ctags · строки 490–498

```
494 Перебор — for (FComputeDataProviderRenderProxy* DataProvider : DataProviderRenderProxies)
496   Операция — delete DataProvider
```

<a id="sym-601567"></a>

## FComputeGraphTaskWorker::FAsyncReadback::~FAsyncReadback

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeGraphWorker.cpp, строка 500 · function

```
FComputeGraphTaskWorker::FAsyncReadback::~FAsyncReadback()
```

Границы Ctags · строки 500–507

```
502 Если (ensure(Readback))
504   Операция — delete Readback
505   Записывает в Readback значение nullptr
```

<a id="sym-601568"></a>

## UComputeKernel::PostLoad

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernel.cpp, строка 10 · function

```
void UComputeKernel::PostLoad()
```

AST · строки 10–17

```
12 Вызывает Super::PostLoad()
13 Если (KernelSource != nullptr)
15   Вызывает KernelSource->ConditionalPostLoad()
```

<a id="sym-601569"></a>

## FComputeKernelPermutationVector::AddPermutation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelPermutationVector.cpp, строка 9 · function

```
void FComputeKernelPermutationVector::AddPermutation(FString const & Name,uint32 NumValues)
```

AST · строки 9–30

```
11 Вызывает check(NumValues > 0)
13 Объявляет — uint32& PackedPermutationBits = Permutations.FindOrAdd(Name);
14 Если (PackedPermutationBits != 0)
17   Объявляет — FPermutationBits PermutationBits;
18   Записывает в PermutationBits.PackedValue значение PackedPermutationBits
19   Вызывает check(PermutationBits.NumValues == NumValues)
20   Завершает вызов без значения
23 Объявляет — FPermutationBits PermutationBits;
24 Записывает в PermutationBits.BitIndex значение BitCount
25 Записывает в PermutationBits.NumValues значение NumValues
26 Записывает в PackedPermutationBits значение PermutationBits.PackedValue
28 Обновляет BitCount операцией += с FMath::CeilLogTwo(NumValues)
29 Вызывает check(BitCount <= 32)
```

<a id="sym-601570"></a>

## FComputeKernelPermutationVector::AddPermutationSet

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelPermutationVector.cpp, строка 32 · function

```
void FComputeKernelPermutationVector::AddPermutationSet(struct FComputeKernelPermutationSet const & PermutationSet)
```

AST · строки 32–38

```
34 Перебор — for (FComputeKernelPermutationBool const& Permuation : PermutationSet.BooleanOptions)
36   Вызывает AddPermutation(Permuation.Name, 1)
```

<a id="sym-601571"></a>

## FComputeKernelPermutationVector::GetPermutationBits

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelPermutationVector.cpp, строка 40 · function

```
uint32 FComputeKernelPermutationVector::GetPermutationBits(FString const & Name,uint32 PrecomputedNameHash,uint32 Value) const
```

AST · строки 40–52

```
42 Объявляет — uint32 const* PackedPermutationBits = Permutations.FindByHash(PrecomputedNameHash, Name);
43 Если (!ensure(PackedPermutationBits != nullptr))
45   Возвращает 0
48 Объявляет — FComputeKernelPermutationVector::FPermutationBits PermutationBits;
49 Записывает в PermutationBits.PackedValue значение *PackedPermutationBits
50 Вызывает ensure(Value < PermutationBits.NumValues)
51 Возвращает (Value << PermutationBits.BitIndex)
```

<a id="sym-601572"></a>

## FComputeKernelPermutationVector::GetPermutationBits

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelPermutationVector.cpp, строка 54 · function

```
uint32 FComputeKernelPermutationVector::GetPermutationBits(FString const & Name,uint32 Value) const
```

AST · строки 54–57

```
56 Возвращает GetPermutationBits(Name, GetTypeHash(Name), Value)
```

<a id="sym-601573"></a>

## FComputeKernelShader::FComputeKernelShader

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShader.cpp, строка 9 · function

```
,FComputeKernelShader,TEXT ("/Plugin/ComputeFramework/Private/ComputeKernel.usf"),TEXT ("__"),SF_Compute FComputeKernelShader::FComputeKernelShader(const FComputeKernelShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 9–22

```
10 Инициализирует — : FShader(Initializer)
12 Объявляет — const FShaderParametersMetadata& ShaderParametersMetadata = static_cast<const FComputeKernelShaderType::FParameters*>(Initializer.Parameters)->ShaderParamMetadata;
15 Вызывает Bindings.BindForLegacyShaderParameters( this, Initializer.PermutationId, Initializer.ParameterMap, ShaderParametersMetadata, true )
```

<a id="sym-601574"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderCompilationManager.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogComputeKernelShaderCompiler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-601575"></a>

## FComputeKernelShaderCompilationManager::Tick

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderCompilationManager.cpp, строка 31 · function

```
void FComputeKernelShaderCompilationManager::Tick(float DeltaSeconds)
```

Передаёт управление ProcessAsyncResults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает ProcessAsyncResults()
```

<a id="sym-601576"></a>

## FComputeKernelShaderCompilationManager::AddJobs

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderCompilationManager.cpp, строка 36 · function

```
void FComputeKernelShaderCompilationManager::AddJobs(TArray<FShaderCommonCompileJobPtr> InNewJobs)
```

AST · строки 36–60

```
38 Вызывает check(IsInGameThread())
39 Вызывает JobQueue.Append(InNewJobs)
41 Перебор — for (FShaderCommonCompileJobPtr& Job : InNewJobs)
43   Объявляет — FComputeKernelShaderMapCompileResults& ShaderMapInfo = ComputeKernelShaderMapJobs.FindOrAdd(Job->Id);
44   Операция — ShaderMapInfo.NumJobsQueued++
46   Объявляет — FShaderCompileJob* CurrentJob = Job->GetSingleShaderJob();
48   Записывает в CurrentJob->Input.DumpDebugInfoRootPath значение GShaderCompilingManager->GetAbsoluteShaderDebugInfoDirectory() / CurrentJob->Input.ShaderPlatformName.ToString()
49   Вызывает FPaths::NormalizeDirectoryName(CurrentJob->Input.DumpDebugInfoRootPath)
51   Вызывает CurrentJob->Input.DebugExtension.Empty()
52   Вызывает CurrentJob->Input.DumpDebugInfoPath.Empty()
53   Если (GShaderCompilingManager->GetDumpShaderDebugInfo() == FShaderCompilingManager::EDumpShaderDebugInfo::Always)
55     Записывает в CurrentJob->Input.DumpDebugInfoRootPath значение GShaderCompilingManager->CreateShaderDebugInfoPath(CurrentJob->Input)
59 Вызывает GShaderCompilingManager->SubmitJobs(InNewJobs, FString(), FString())
```

<a id="sym-601577"></a>

## FComputeKernelShaderCompilationManager::ProcessAsyncResults

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderCompilationManager.cpp, строка 62 · function

```
void FComputeKernelShaderCompilationManager::ProcessAsyncResults()
```

AST · строки 62–107

```
64 Вызывает check(IsInGameThread())
67 Цикл — for (int32 JobIndex = JobQueue.Num() - 1; JobIndex >= 0; JobIndex--)
69   Объявляет — auto CurrentJob = JobQueue[JobIndex]->GetSingleShaderJob();
71   Если (CurrentJob->GetStatus() != EShaderCompileJobStatus::Released)
73     Переходит к следующей итерации — continue;
76   Записывает в CurrentJob->bSucceeded значение CurrentJob->Output.bSucceeded
77   Если (CurrentJob->Output.bSucceeded)
79     Вызывает UE_LOGF(LogComputeKernelShaderCompiler, Verbose, "GPU shader compile succeeded. Id %d", CurrentJob->Id)
81   Иначе
83     Вызывает UE_LOGF(LogComputeKernelShaderCompiler, Verbose, "GPU shader compile failed! Id %d", CurrentJob->Id)
86   Объявляет — FComputeKernelShaderMapCompileResults& ShaderMapResults = ComputeKernelShaderMapJobs.FindChecked(CurrentJob->Id);
87   Вызывает ShaderMapResults.FinishedJobs.Add(JobQueue[JobIndex])
88   Записывает в ShaderMapResults.bAllJobsSucceeded значение ShaderMapResults.bAllJobsSucceeded && CurrentJob->bSucceeded
89   Вызывает JobQueue.RemoveAt(JobIndex)
92 Цикл — for (TMap<int32, FComputeKernelShaderMapCompileResults>::TIterator It(ComputeKernelShaderMapJobs); It; ++It)
94   Объявляет — const FComputeKernelShaderMapCompileResults& Results = It.Value();
96   Если (Results.FinishedJobs.Num() == Results.NumJobsQueued)
98     Вызывает PendingFinalizeComputeKernelShaderMaps.Add(It.Key(), FComputeKernelShaderMapCompileResults(Results))
99     Вызывает It.RemoveCurrent()
103 Если (PendingFinalizeComputeKernelShaderMaps.Num() > 0)
105   Вызывает ProcessCompiledComputeKernelShaderMaps(PendingFinalizeComputeKernelShaderMaps, 10)
```

<a id="sym-601578"></a>

## ParseShaderCompilerError

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderCompilationManager.cpp, строка 109 · function

```
bool ParseShaderCompilerError(FShaderCompilerError const & InError,bool bInCompilationSucceeded,FComputeKernelCompileMessage & OutMessage)
```

AST · строки 109–184

```
111 Объявляет — FShaderCompilerError Error = InError;
113 Если (Error.StrippedErrorMessage.RemoveFromStart(TEXT("error: ")))
115   Записывает в OutMessage.Type значение FComputeKernelCompileMessage::EMessageType::Error
117 Иначе
117   Если (Error.StrippedErrorMessage.RemoveFromStart(TEXT("warning: ")))
119     Записывает в OutMessage.Type значение FComputeKernelCompileMessage::EMessageType::Warning
121   Иначе
121     Если (Error.StrippedErrorMessage.RemoveFromStart(TEXT("note: ")))
123       Записывает в OutMessage.Type значение FComputeKernelCompileMessage::EMessageType::Info
125     Иначе
128       Записывает в OutMessage.Type значение bInCompilationSucceeded ? FComputeKernelCompileMessage::EMessageType::Warning : FComputeKernelCompileMessage::EMessageType::Error
131 Записывает в OutMessage.Text значение Error.StrippedErrorMessage
132 Записывает в OutMessage.VirtualFilePath значение Error.ErrorVirtualFilePath
136 Если (OutMessage.VirtualFilePath.RemoveFromStart(TEXT("/Engine/Generated/DataInterface/")))
138   Вызывает OutMessage.VirtualFilePath.MidInline(OutMessage.VirtualFilePath.Find(TEXT("/")))
141 Если (OutMessage.VirtualFilePath.StartsWith(TEXT("/")) && !OutMessage.VirtualFilePath.StartsWith(TEXT("/Engine/Generated/")))
143   Записывает в OutMessage.RealFilePath значение GetShaderSourceFilePath(OutMessage.VirtualFilePath)
147 Объявляет — FString Line, Column;
149 Если (!Error.ErrorLineString.Split(TEXT(","), &Line, &Column))
152   Если (Error.ErrorLineString.IsNumeric())
154     Записывает в Line значение Error.ErrorLineString
155     Вызывает Column.Empty()
157   Иначе
159     Вызывает Line.Empty()
160     Вызывает Column.Empty()
164 Если (Line.IsNumeric())
166   Вызывает LexFromString(OutMessage.Line, *Line)
169 Если (Column.IsNumeric())
171   Вызывает LexFromString(OutMessage.ColumnStart, *Column)
172   Записывает в OutMessage.ColumnEnd значение OutMessage.ColumnStart
174   Если (Error.HasLineMarker())
176     Перебор — for (TCHAR Character : Error.HighlightedLineMarker)
178       Обновляет OutMessage.ColumnEnd операцией += с (Character == TEXT('~')) ? 1 : 0
183 Возвращает true
```

<a id="sym-601579"></a>

## LogShaderCompilerErrors

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderCompilationManager.cpp, строка 186 · function

```
void LogShaderCompilerErrors(FComputeKernelCompileResults const & Results)
```

AST · строки 186–220

```
188 Перебор — for (FComputeKernelCompileMessage const& Message : Results.Messages)
190   Объявляет — FString Path = Message.RealFilePath.IsEmpty() ? Message.VirtualFilePath : Message.RealFilePath;
192   Объявляет — const bool bPreparePathForVisualStudioHotlink = !Message.RealFilePath.IsEmpty() && FPlatformMisc::IsDebuggerPresent();
193   Если (bPreparePathForVisualStudioHotlink)
196     Записывает в Path значение TEXT("\n") + IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*Message.RealFilePath)
199   Объявляет — FString Line;
200   Если (Message.ColumnStart == Message.ColumnEnd)
202     Записывает в Line значение FString::Printf(TEXT("(%d,%d)"), Message.Line, Message.ColumnStart)
204   Иначе
206     Записывает в Line значение FString::Printf(TEXT("(%d,%d-%d)"), Message.Line, Message.ColumnStart, Message.ColumnEnd)
209   Объявляет — FString MessageText = FString::Printf(TEXT("%s%s: %s"), *Path, *Line, *Message.Text);
211   Если (Message.Type == FComputeKernelCompileMessage::EMessageType::Warning)
213     Вызывает UE_LOGF(LogComputeKernelShaderCompiler, Warning, "%ls", *MessageText)
215   Иначе
215     Если (Message.Type == FComputeKernelCompileMessage::EMessageType::Error)
217       Вызывает UE_LOGF(LogComputeKernelShaderCompiler, Error, "%ls", *MessageText)
```

<a id="sym-601580"></a>

## FComputeKernelShaderCompilationManager::ProcessCompiledComputeKernelShaderMaps

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderCompilationManager.cpp, строка 222 · function

```
void FComputeKernelShaderCompilationManager::ProcessCompiledComputeKernelShaderMaps(TMap<int32,FComputeKernelShaderMapFinalizeResults> & CompiledShaderMaps,float TimeBudget)
```

AST с фрагментами · строки 222–408

```
227 Вызывает check(IsInGameThread())
230 Объявляет — TArray<TRefCountPtr<FComputeKernelShaderMap> > LocalShaderMapReferences;
231 Объявляет — TMap<FComputeKernelResource*, FComputeKernelShaderMap*> KernelsToUpdate;
235 Цикл — for (TMap<int32, FComputeKernelShaderMapFinalizeResults>::TIterator ProcessIt(CompiledShaderMaps); ProcessIt; ++ProcessIt)
237   Объявляет — TRefCountPtr<FComputeKernelShaderMap> ShaderMap = nullptr;
238   Объявляет — TArray<FComputeKernelResource*> KernelsArray;
239   Объявляет — bool bFoundShaderMap = false;
241   Цикл — for (TMap<TRefCountPtr<FComputeKernelShaderMap>, TArray<FComputeKernelResource*> >::TIterator ShaderMapIt(FComputeKernelShaderMap::GetInFlightShaderMaps()); ShaderMapIt; ++ShaderMapIt)
243     Если (ShaderMapIt.Key()->GetCompilingId() == ProcessIt.Key())
245       Записывает в ShaderMap значение ShaderMapIt.Key()
246       Записывает в KernelsArray значение ShaderMapIt.Value()
247       Записывает в bFoundShaderMap значение true
248       Выходит из ближайшего цикла или switch — break;
252   Если (bFoundShaderMap && ShaderMap)
254     Объявляет — FComputeKernelShaderMapFinalizeResults& CompileResults = ProcessIt.Value();
255     Объявляет — TArray<FShaderCommonCompileJobPtr>& ResultArray = CompileResults.FinishedJobs;
256     Объявляет — FComputeKernelCompileResults ProcessedCompileResults;
257     Объявляет — bool bSuccess = true;
259     Цикл — for (int32 JobIndex = 0; JobIndex < ResultArray.Num(); JobIndex++)
261       Объявляет — FShaderCompileJob& CurrentJob = static_cast<FShaderCompileJob&>(*ResultArray[JobIndex].GetReference());
262       Записывает в bSuccess значение bSuccess && CurrentJob.bSucceeded
264       Если (bSuccess)
266         Вызывает check(CurrentJob.Output.ShaderCode.GetShaderCodeSize() > 0)
269       Если (GShowComputeKernelShaderWarnings || !CurrentJob.bSucceeded)
271         Объявляет — TArray<FShaderCompilerError> Errors = CurrentJob.Output.Errors;
272         Вызывает FShaderCompilerError::ExtractSourceLocations(Errors)
274         Цикл — for (int32 ErrorIndex = 0; ErrorIndex < Errors.Num(); ErrorIndex++)
276           Объявляет — FComputeKernelCompileMessage Message;
277           Если (ParseShaderCompilerError(Errors[ErrorIndex], CurrentJob.Output.bSucceeded, Message))
279             Вызывает ProcessedCompileResults.Messages.AddUnique(Message)
283         Если (ProcessedCompileResults.Messages.Num())
285           Вызывает UE_LOGF(LogComputeKernelShaderCompiler, Verbose, "There were errors for job \"%ls\"", *CurrentJob.Input.DebugGroupName)
288       Иначе
290         Вызывает UE_LOGF(LogComputeKernelShaderCompiler, Verbose, "There were NO errors for job \"%ls\"", *CurrentJob.Input.DebugGroupName)
294     Объявляет — bool bShaderMapComplete = true;
296     Если (bSuccess)
298       Записывает в bShaderMapComplete значение ShaderMap->ProcessCompilationResults(ResultArray, CompileResults.FinalizeJobIndex, TimeBudget)
301     Если (bShaderMapComplete)
303       Вызывает ShaderMap->SetCompiledSuccessfully(bSuccess)
306       Вызывает LocalShaderMapReferences.Add(ShaderMap)
307       Вызывает FComputeKernelShaderMap::GetInFlightShaderMaps().Remove(ShaderMap)
309       Перебор — for (FComputeKernelResource* Kernel : KernelsArray)
311         Объявляет — FComputeKernelShaderMap* CompletedShaderMap = ShaderMap;
313         Вызывает Kernel->RemoveOutstandingCompileId(ShaderMap->GetCompilingId())
317         Если (Kernel->IsSame(CompletedShaderMap->GetShaderMapId()))
319           Если (!bSuccess)
322             Вызывает LogShaderCompilerErrors(ProcessedCompileResults)
323             Вызывает Kernel->SetCompilationResults(ProcessedCompileResults)
324             Вызывает KernelsToUpdate.Add(Kernel, nullptr)
326           Иначе
331             Если (CompletedShaderMap->IsComplete(Kernel, true))
333               Вызывает KernelsToUpdate.Add(Kernel, CompletedShaderMap)
336             Если (GShowComputeKernelShaderWarnings && ProcessedCompileResults.Messages.Num() > 0)
338               Вызывает UE_LOGF(LogComputeKernelShaderCompiler, Warning, "Warnings while compiling ComputeKernel %ls for platform %ls:", *Kernel->GetFriendlyName(), *LegacyShaderPlatformToShaderFormat(ShaderMap->GetShaderPlatform()).ToString())
342               Вызывает LogShaderCompilerErrors(ProcessedCompileResults)
343               Вызывает Kernel->SetCompilationResults(ProcessedCompileResults)
347         Иначе
349           Если (CompletedShaderMap->IsComplete(Kernel, true))
351             Объявляет — const FString ShaderFormatName = FDataDrivenShaderPlatformInfo::GetShaderFormat(ShaderMap->GetShaderPlatform()).ToString();
352             Если (bSuccess)
354               Объявляет — const FString SuccessMessage = FString::Printf(TEXT("%s: %s shader compilation success!"), *Kernel->GetFriendlyName(), *ShaderFormatName);
355               Вызывает Kernel->NotifyCompilationFinished(SuccessMessage)
357             Иначе
359               Объявляет — const FString FailMessage = FString::Printf(TEXT("%s: %s shader compilation failed."), *Kernel->GetFriendlyName(), *ShaderFormatName);
360               Вызывает Kernel->NotifyCompilationFinished(FailMessage)
367       Вызывает ResultArray.Empty()
368       Вызывает ProcessIt.RemoveCurrent()
371     Если (TimeBudget < 0)
373       Выходит из ближайшего цикла или switch — break;
378 Если (KernelsToUpdate.Num() > 0)
380   Цикл — for (TMap<FComputeKernelResource*, FComputeKernelShaderMap*>::TConstIterator It(KernelsToUpdate); It; ++It)
382     Объявляет — FComputeKernelResource* Kernel = It.Key();
383     Объявляет — FComputeKernelShaderMap* ShaderMap = It.Value();
385     Вызывает Kernel->SetGameThreadShaderMap(It.Value())
387     Вызывает ENQUEUE_RENDER_COMMAND(FSetShaderMapOnComputeKernel)( [Kernel, ShaderMap](FRHICommandListImmediate& RHICmdList) { Kernel->SetRenderingThreadShaderMap(ShaderMap); })
393     Если (ShaderMap && ShaderMap->CompiledSuccessfully())
395       Объявляет — const FString ShaderFormatName = FDataDrivenShaderPlatformInfo::GetShaderFormat(ShaderMap->GetShaderPlatform()).ToString();
396       Объявляет — const FString SuccessMessage = FString::Printf(TEXT("%s: %s shader compilation success!"), *Kernel->GetFriendlyName(), *ShaderFormatName);
399       Вызывает Kernel->NotifyCompilationFinished(SuccessMessage)
401     Иначе
403       Объявляет — const FString FailMessage = FString::Printf(TEXT("%s: Shader compilation failed."), *Kernel->GetFriendlyName());
404       Вызывает Kernel->NotifyCompilationFinished(FailMessage)
```

<a id="sym-601581"></a>

## FComputeKernelShaderCompilationManager::ProcessCompiledComputeKernelShaderMaps::__anon3ae562c70102

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderCompilationManager.cpp, строка 389 · function

```
FComputeKernelShaderCompilationManager::ProcessCompiledComputeKernelShaderMaps::__anon3ae562c70102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 389–391

```
388 Захват лямбды — [Kernel, ShaderMap]
390 Вызывает Kernel->SetRenderingThreadShaderMap(ShaderMap)
```

<a id="sym-601582"></a>

## FComputeKernelShaderCompilationManager::FinishCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderCompilationManager.cpp, строка 410 · function

```
void FComputeKernelShaderCompilationManager::FinishCompilation(const TCHAR * InKernelName,const TArray<int32> & ShaderMapIdsToFinishCompiling)
```

AST · строки 410–418

```
412 Вызывает check(!FPlatformProperties::RequiresCookedData())
414 Вызывает GShaderCompilingManager->FinishCompilation(NULL, ShaderMapIdsToFinishCompiling)
415 Вызывает ProcessAsyncResults()
417 Вызывает check(!Algo::AnyOf(ShaderMapIdsToFinishCompiling, [this](int32 ShaderMapId) { return ComputeKernelShaderMapJobs.Contains(ShaderMapId); }))
```

<a id="sym-601583"></a>

## FComputeKernelShaderCompilationManager::FinishCompilation::__anon3ae562c70202

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderCompilationManager.cpp, строка 417 · function

```
FComputeKernelShaderCompilationManager::FinishCompilation::__anon3ae562c70202(int32 ShaderMapId)
```

Лямбда AST · строки 417–417

```
417 Захват лямбды — [this]
417 Возвращает ComputeKernelShaderMapJobs.Contains(ShaderMapId)
```

<a id="sym-601584"></a>

## FComputeKernelShaderCompilationManager::CancelCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderCompilationManager.cpp, строка 420 · function

```
void FComputeKernelShaderCompilationManager::CancelCompilation(const TCHAR * InKernelName,const TArray<int32> & ShaderMapIdsToCancelCompiling)
```

AST · строки 420–430

```
422 Вызывает check(!FPlatformProperties::RequiresCookedData())
423 Вызывает GShaderCompilingManager->CancelCompilation(NULL, ShaderMapIdsToCancelCompiling)
425 Перебор — for (int32 ShaderMapId : ShaderMapIdsToCancelCompiling)
427   Вызывает JobQueue.RemoveAll([ShaderMapId](const FShaderCommonCompileJobPtr Job) { return Job->Id == ShaderMapId; })
428   Вызывает ComputeKernelShaderMapJobs.Remove(ShaderMapId)
```

<a id="sym-601585"></a>

## FComputeKernelShaderCompilationManager::CancelCompilation::__anon3ae562c70302

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderCompilationManager.cpp, строка 427 · function

```
FComputeKernelShaderCompilationManager::CancelCompilation::__anon3ae562c70302(const FShaderCommonCompileJobPtr Job)
```

Лямбда AST · строки 427–427

```
427 Захват лямбды — [ShaderMapId]
427 Возвращает Job->Id == ShaderMapId
```

<a id="sym-601586"></a>

## ComputeKernelShaderCookStats::__anonf64b7c4b0102

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 29 · function

```
ComputeKernelShaderCookStats::__anonf64b7c4b0102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 29–34

```
28 Захват лямбды — []
30 Вызывает UsageStats.LogStats(AddStat, TEXT("ComputeKernelShader.Usage"), TEXT(""))
31 Вызывает AddStat(TEXT("ComputeKernelShader.Misc"), FCookStatsManager::CreateKeyValueArray( TEXT("ShadersCompiled"), ShadersCompiled ))
```

<a id="sym-601587"></a>

## ShouldCacheComputeKernelShader

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 54 · function

```
bool ShouldCacheComputeKernelShader(const FComputeKernelShaderType * InShaderType,EShaderPlatform InPlatform,const FComputeKernelResource * InKernel)
```

AST · строки 54–57

```
56 Возвращает InShaderType->ShouldCache(InPlatform, InKernel) && InKernel->ShouldCache(InPlatform, InShaderType)
```

<a id="sym-601588"></a>

## FComputeKernelShaderMapId::GetComputeKernelHash

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 61 · function

```
uint64 FComputeKernelShaderMapId::GetComputeKernelHash() const
```

AST · строки 61–69

```
63 Объявляет — FXxHash64Builder HashState;
65 Вызывает HashState.Update((const uint8*)&ShaderCodeHash, sizeof(ShaderCodeHash))
66 Вызывает HashState.Update((const uint8*)&FeatureLevel, sizeof(FeatureLevel))
68 Возвращает HashState.Finalize().Hash
```

<a id="sym-601589"></a>

## FComputeKernelShaderMapId::operator ==

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 77 · function

```
bool FComputeKernelShaderMapId::operator ==(const FComputeKernelShaderMapId & InReferenceSet) const
```

AST · строки 77–106

```
79 Если ( ShaderCodeHash != InReferenceSet.ShaderCodeHash || FeatureLevel != InReferenceSet.FeatureLevel)
82   Возвращает false
85 Если (ShaderTypeDependencies.Num() != InReferenceSet.ShaderTypeDependencies.Num())
87   Возвращает false
90 Если (LayoutParams != InReferenceSet.LayoutParams)
92   Возвращает false
95 Цикл — for (int32 ShaderIndex = 0; ShaderIndex < ShaderTypeDependencies.Num(); ShaderIndex++)
97   Объявляет — const FShaderTypeDependency& ShaderTypeDependency = ShaderTypeDependencies[ShaderIndex];
99   Если (ShaderTypeDependency != InReferenceSet.ShaderTypeDependencies[ShaderIndex])
101     Возвращает false
105 Возвращает true
```

<a id="sym-601590"></a>

## FComputeKernelShaderMapId::AppendKeyString

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 109 · function

```
void FComputeKernelShaderMapId::AppendKeyString(FString & OutKeyString) const
```

AST · строки 109–126

```
111 Вызывает OutKeyString.Appendf(TEXT("%llX"), ShaderCodeHash)
112 Вызывает OutKeyString.AppendChar('_')
115 Объявляет — const FSHAHash LayoutHash = GetShaderTypeLayoutHash(StaticGetTypeLayoutDesc<FComputeKernelShaderMapContent>(), LayoutParams);
116 Вызывает OutKeyString.AppendChar('_')
117 Вызывает LayoutHash.AppendString(OutKeyString)
118 Вызывает OutKeyString.AppendChar('_')
122 Вызывает LayoutParams.AppendKeyString(OutKeyString)
125 Вызывает AppendKeyStringShaderDependencies(MakeArrayView(ShaderTypeDependencies), LayoutParams, OutKeyString)
```

<a id="sym-601591"></a>

## FComputeKernelShaderType::BeginCompileShader

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 132 · function

```
void FComputeKernelShaderType::BeginCompileShader(uint32 InShaderMapId,int32 PermutationId,const FComputeKernelResource * InKernel,FSharedShaderCompilerEnvironment * InCompilationEnvironment,EShaderPlatform InPlatform,TArray<FShaderCommonCompileJobPtr> & NewJobs,FShaderTarget InTarget)
```

AST · строки 132–185

```
142 Объявляет — FShaderCompileJob* NewJob = GShaderCompilingManager->PrepareShaderCompileJob( InShaderMapId, FShaderCompileJobKey(this, InPlatform, nullptr, PermutationId), EShaderCompileJobPriority::Normal );
148 Объявляет — TCHAR const* SourceFilePath = TEXT("/Plugin/ComputeFramework/Private/ComputeKernel.usf");
149 Объявляет — TCHAR const* GeneratedFilePath = TEXT("/Plugin/ComputeFramework/Generated/ComputeKernel.ush");
151 Записывает в NewJob->ShaderParameters значение MakeShared<const FParameters, ESPMode::ThreadSafe>(*InKernel->GetShaderParamMetadata())
152 Записывает в NewJob->Input.SharedEnvironment значение InCompilationEnvironment
153 Записывает в NewJob->Input.Target значение InTarget
154 Записывает в NewJob->Input.ShaderFormat значение LegacyShaderPlatformToShaderFormat(InPlatform)
155 Записывает в NewJob->Input.VirtualSourceFilePath значение SourceFilePath
156 Записывает в NewJob->Input.EntryPointName значение InKernel->GetEntryPoint()
157 Вызывает NewJob->Input.Environment.IncludeVirtualPathToContentsMap.Add(GeneratedFilePath, InKernel->GetHLSLSource())
158 Вызывает UE_LOGF(LogComputeFramework, Verbose, "%ls", *InKernel->GetHLSLSource())
160 Вызывает AddUniformBufferIncludesToEnvironment(NewJob->Input.Environment, InPlatform)
162 Объявляет — FShaderCompilerEnvironment& ShaderEnvironment = NewJob->Input.Environment;
164 Вызывает UE_LOGF(LogComputeFramework, Verbose, "			%ls", GetName())
165 Вызывает COOK_STAT(ComputeKernelShaderCookStats::ShadersCompiled++)
167 Вызывает InKernel->SetupCompileEnvironment(PermutationId, ShaderEnvironment)
170 Вызывает SetupCompileEnvironment(InPlatform, InKernel, ShaderEnvironment)
172 Вызывает ::GlobalBeginCompileShader( InKernel->GetFriendlyName(), nullptr, this, nullptr,//ShaderPipeline, PermutationId, SourceFilePath, *InKernel->GetEntryPoint(), FShaderTarget(GetFrequency(), InPlatform), NewJob->Input )
184 Вызывает NewJobs.Add(FShaderCommonCompileJobPtr(NewJob))
```

<a id="sym-601592"></a>

## FComputeKernelShaderType::FinishCompileShader

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 192 · function

```
FShader * FComputeKernelShaderType::FinishCompileShader(uint64 InShaderMapHash,const FShaderCompileJob & InCurrentJob,const FString & InDebugDescription) const
```

AST · строки 192–214

```
198 Вызывает check(InCurrentJob.bSucceeded)
200 Объявляет — FShader* Shader = ConstructCompiled( FComputeKernelShaderType::CompiledShaderInitializerType( this, static_cast<const FParameters*>(InCurrentJob.ShaderParameters.Get()), InCurrentJob.Key.PermutationId, InCurrentJob.Output, InShaderMapHash, InDebugDescription ) );
211 Вызывает InCurrentJob.Output.ParameterMap.VerifyBindingsAreComplete(GetName(), InCurrentJob.Output.Target, InCurrentJob.Key.VFType)
213 Возвращает Shader
```

<a id="sym-601593"></a>

## FComputeKernelShaderMap::FindId

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 223 · function

```
TRefCountPtr<FComputeKernelShaderMap> FComputeKernelShaderMap::FindId(const FComputeKernelShaderMapId & InShaderMapId,EShaderPlatform InPlatform)
```

AST · строки 223–229

```
225 Объявляет — FScopeLock Lock(&ShaderMapRegistryMutex);
226 Объявляет — TRefCountPtr<FComputeKernelShaderMap> Result = GIdToComputeKernelShaderMap[InPlatform].FindRef(InShaderMapId);
227 Вызывает check(Result == nullptr || !Result->bDeletedThroughDeferredCleanup)
228 Возвращает Result
```

<a id="sym-601594"></a>

## GetComputeKernelShaderMapKeyString

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 234 · function

```
FString GetComputeKernelShaderMapKeyString(const FComputeKernelShaderMapId & InShaderMapId,EShaderPlatform InPlatform)
```

AST · строки 234–241

```
236 Объявляет — const FName Format = LegacyShaderPlatformToShaderFormat(InPlatform);
237 Объявляет — FString ShaderMapKeyString = Format.ToString() + TEXT("_") + FString(FString::FromInt(GetTargetPlatformManagerRef().ShaderFormatVersion(Format))) + TEXT("_");
238 Вызывает ShaderMapAppendKeyString(InPlatform, ShaderMapKeyString)
239 Вызывает InShaderMapId.AppendKeyString(ShaderMapKeyString)
240 Возвращает FDerivedDataCacheInterface::BuildCacheKey(TEXT("CKERSM"), COMPUTEKERNEL_DERIVEDDATA_VER, *ShaderMapKeyString)
```

<a id="sym-601595"></a>

## FComputeKernelShaderMap::LoadFromDerivedDataCache

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 243 · function

```
void FComputeKernelShaderMap::LoadFromDerivedDataCache(const FComputeKernelResource * InKernel,const FComputeKernelShaderMapId & InShaderMapId,EShaderPlatform InPlatform,TRefCountPtr<FComputeKernelShaderMap> & InOutShaderMap)
```

AST с фрагментами · строки 243–283

```
245 Если (InOutShaderMap != nullptr)
247   Вызывает check(InOutShaderMap->GetShaderPlatform() == InPlatform)
249 Иначе
252   Вложенное определение — STAT(double ComputeKernelShaderDDCTime = 0);
281   Вызывает INC_FLOAT_STAT_BY(STAT_ShaderCompiling_DDCLoading,(float)ComputeKernelShaderDDCTime)
```

<a id="sym-601596"></a>

## FComputeKernelShaderMap::SaveToDerivedDataCache

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 285 · function

```
void FComputeKernelShaderMap::SaveToDerivedDataCache()
```

AST с фрагментами · строки 285–298

```
287 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = ComputeKernelShaderCookStats::UsageStats.TimeSyncWork())
287 Операция — ;
289 Объявляет — TArray<uint8> SaveData;
290 Объявляет — FMemoryWriter Ar(SaveData, true);
291 Вызывает Serialize(Ar)
293 Объявляет — const FString DataKey = GetComputeKernelShaderMapKeyString(GetContent()->ShaderMapId, GetShaderPlatform());
295 Вызывает GetDerivedDataCacheRef().Put(*DataKey, SaveData, GetFriendlyName())
297 Вызывает COOK_STAT(Timer.AddMiss(SaveData.Num()))
```

<a id="sym-601597"></a>

## FComputeKernelShaderMap::Compile

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 306 · function

```
void FComputeKernelShaderMap::Compile(FComputeKernelResource * InKernel,const FComputeKernelShaderMapId & InShaderMapId,TRefCountPtr<FSharedShaderCompilerEnvironment> InCompilationEnvironment,const FComputeKernelCompilationOutput & InComputeKernelCompilationOutput,EShaderPlatform InPlatform,bool bSynchronousCompile,bool bApplyCompletedShaderMapForRendering)
```

AST · строки 306–422

```
316 Если (FPlatformProperties::RequiresCookedData())
318   Вызывает UE_LOGF(LogComputeFramework, Fatal, "Trying to compile ComputeKernel shader %ls at run-time, which is not supported on consoles!", *InKernel->GetFriendlyName() )
319   Завершает вызов без значения
322 Вызывает check(IsInGameThread())
326 Вызывает check(NumRefs > 0)
328 Если (TArray<FComputeKernelResource*>* ExistingKernels = ComputeKernelShaderMapsBeingCompiled.Find(this))
330   Вызывает check(!bSynchronousCompile)
331   Вызывает ExistingKernels->AddUnique(InKernel)
332   Завершает вызов без значения
336 Записывает в CompilingId значение FShaderCommonCompileJob::GetNextJobId()
337 Вызывает UE_LOGF(LogComputeFramework, Verbose, "CompilingId = %p %d", InKernel, CompilingId)
338 Вызывает InKernel->AddCompileId(CompilingId)
341 Вызывает InKernel->SetupShaderCompilationEnvironment(InPlatform, *InCompilationEnvironment)
344 Объявляет — FComputeKernelShaderMapContent* NewContent = new FComputeKernelShaderMapContent(InPlatform);
345 Записывает в NewContent->FriendlyName значение InKernel->GetFriendlyName()
346 Записывает в NewContent->CompilationOutput значение InComputeKernelCompilationOutput
347 Записывает в NewContent->ShaderMapId значение InShaderMapId
348 Вызывает AssignContent(NewContent)
350 Объявляет — uint32 NumShaders = 0;
351 Объявляет — TArray<FShaderCommonCompileJobPtr> NewJobs;
354 Цикл — for(TLinkedList<FShaderType*>::TIterator ShaderTypeIt(FShaderType::GetTypeList());ShaderTypeIt;ShaderTypeIt.Next())
356   Объявляет — FComputeKernelShaderType* ShaderType = ShaderTypeIt->GetComputeKernelShaderType();
357   Если (ShaderType && ShouldCacheComputeKernelShader(ShaderType, InPlatform, InKernel))
360     Вызывает checkf(InShaderMapId.ContainsShaderType(ShaderType), TEXT("Compute shader map %s missing expected shader type %s"), *GetFriendlyName(), ShaderType->GetName())
363     Объявляет — TArray<FString> ShaderErrors;
365     Цикл — for (int32 PermutationId = 0; PermutationId < InKernel->GetNumPermutations(); ++PermutationId)
368       Если (!NewContent->HasShader(ShaderType, PermutationId))
370         Вызывает ShaderType->BeginCompileShader( CompilingId, PermutationId, InKernel, InCompilationEnvironment, InPlatform, NewJobs, FShaderTarget(ShaderType->GetFrequency(), GetShaderPlatform()) )
380       Операция — NumShaders++
383   Иначе
383     Если (ShaderType)
385       Вызывает InKernel->RemoveOutstandingCompileId(CompilingId)
386       Объявляет — const FString ShaderFormatName = FDataDrivenShaderPlatformInfo::GetShaderFormat(InPlatform).ToString();
388       Объявляет — FString Message = FString::Printf(TEXT("%s: Compilation not supported on %s."), *InKernel->GetFriendlyName(), *ShaderFormatName);
391       Вызывает InKernel->NotifyCompilationFinished(Message)
395 Вызывает UE_LOGF(LogComputeFramework, Verbose, "		%u Shaders", NumShaders)
398 Вызывает Register(InPlatform)
401 Записывает в bCompilationFinalized значение false
404 Записывает в bCompiledSuccessfully значение false
406 Если (NumShaders > 0)
408   Вызывает GComputeKernelShaderCompilationManager.AddJobs(NewJobs)
410   Объявляет — TArray<FComputeKernelResource*> NewCorrespondingKernels;
411   Вызывает NewCorrespondingKernels.Add(InKernel)
412   Вызывает ComputeKernelShaderMapsBeingCompiled.Add(this, NewCorrespondingKernels)
416 Если (bSynchronousCompile)
418   Объявляет — TArray<int32> CurrentShaderMapId;
419   Вызывает CurrentShaderMapId.Add(CompilingId)
420   Вызывает GComputeKernelShaderCompilationManager.FinishCompilation(*NewContent->FriendlyName, CurrentShaderMapId)
```

<a id="sym-601598"></a>

## FComputeKernelShaderMap::ProcessCompilationResultsForSingleJob

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 424 · function

```
FShader * FComputeKernelShaderMap::ProcessCompilationResultsForSingleJob(FShaderCompileJob & CurrentJob,uint64 InShaderMapHash)
```

AST · строки 424–441

```
426 Вызывает check(CurrentJob.Id == CompilingId)
428 Вызывает GetResourceCode()->AddShaderCompilerOutput(CurrentJob.Output, CurrentJob.Key, CurrentJob.Input.GenerateDebugInfo())
430 Объявляет — FShader* Shader = nullptr;
432 Объявляет — const FComputeKernelShaderType* ComputeKernelShaderType = CurrentJob.Key.ShaderType->GetComputeKernelShaderType();
433 Вызывает check(ComputeKernelShaderType)
434 Записывает в Shader значение ComputeKernelShaderType->FinishCompileShader(InShaderMapHash, CurrentJob, GetContent()->FriendlyName)
435 Записывает в bCompiledSuccessfully значение CurrentJob.bSucceeded
437 Объявляет — FComputeKernelShader* ComputeKernelShader = static_cast<FComputeKernelShader*>(Shader);
438 Вызывает check(Shader)
439 Вызывает check(!GetContent()->HasShader(ComputeKernelShaderType, CurrentJob.Key.PermutationId))
440 Возвращает GetMutableContent()->FindOrAddShader(ComputeKernelShaderType->GetHashedName(), CurrentJob.Key.PermutationId, Shader)
```

<a id="sym-601599"></a>

## FComputeKernelShaderMap::ProcessCompilationResults

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 443 · function

```
bool FComputeKernelShaderMap::ProcessCompilationResults(const TArray<FShaderCommonCompileJobPtr> & InCompilationResults,int32 & InOutJobIndex,float & InOutTimeBudget)
```

AST · строки 443–474

```
445 Вызывает check(InOutJobIndex < InCompilationResults.Num())
447 Объявляет — double StartTime = FPlatformTime::Seconds();
449 Объявляет — uint64 ShaderMapHash = GetContent()->ShaderMapId.GetComputeKernelHash();
451 Тело цикла — do
453   Вызывает ProcessCompilationResultsForSingleJob(static_cast<FShaderCompileJob&>(*InCompilationResults[InOutJobIndex].GetReference()), ShaderMapHash)
455   Операция — InOutJobIndex++
457   Объявляет — double NewStartTime = FPlatformTime::Seconds();
458   Обновляет InOutTimeBudget операцией -= с NewStartTime - StartTime
459   Записывает в StartTime значение NewStartTime
451 Условие продолжения — ((InOutTimeBudget > 0.0f) && (InOutJobIndex < InCompilationResults.Num()))
463 Если (InOutJobIndex == InCompilationResults.Num())
465   Вызывает FinalizeContent()
467   Вызывает SaveToDerivedDataCache()
469   Записывает в bCompilationFinalized значение true
470   Возвращает true
473 Возвращает false
```

<a id="sym-601600"></a>

## FComputeKernelShaderMap::TryToAddToExistingCompilationTask

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 476 · function

```
bool FComputeKernelShaderMap::TryToAddToExistingCompilationTask(FComputeKernelResource * InKernel)
```

AST · строки 476–491

```
478 Вызывает check(NumRefs > 0)
479 Вызывает check(IsInGameThread())
481 Если (TArray<FComputeKernelResource*>* CorrespondingKernels = ComputeKernelShaderMapsBeingCompiled.Find(this))
483   Вызывает CorrespondingKernels->AddUnique(InKernel)
485   Вызывает UE_LOGF(LogComputeFramework, Verbose, "TryToAddToExistingCompilationTask %p %d", InKernel, GetCompilingId())
487   Возвращает true
490 Возвращает false
```

<a id="sym-601601"></a>

## FComputeKernelShaderMap::IsComputeKernelShaderComplete

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 494 · function

```
bool FComputeKernelShaderMap::IsComputeKernelShaderComplete(const FComputeKernelResource * InKernel,const FComputeKernelShaderType * InShaderType,bool bSilent)
```

AST · строки 494–513

```
497 Если (ShouldCacheComputeKernelShader(InShaderType, GetShaderPlatform(), InKernel))
499   Цикл — for (int32 PermutationId = 0; PermutationId < InKernel->GetNumPermutations(); ++PermutationId)
501     Если (!GetContent()->HasShader((FShaderType*)InShaderType, PermutationId))
503       Если (!bSilent)
505         Вызывает UE_LOGF(LogComputeFramework, Warning, "Incomplete shader %ls, missing FComputeKernelShader %ls.", *InKernel->GetFriendlyName(), InShaderType->GetName())
507       Возвращает false
512 Возвращает true
```

<a id="sym-601602"></a>

## FComputeKernelShaderMap::IsComplete

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 515 · function

```
bool FComputeKernelShaderMap::IsComplete(const FComputeKernelResource * InKernel,bool bSilent)
```

AST · строки 515–542

```
519 Вызывает check(NumRefs > 0)
521 Ветка препроцессора — #if WITH_EDITOR
522   Вызывает check(IsInGameThread())
523   Если (ComputeKernelShaderMapsBeingCompiled.Contains(this))
525     Вызывает check(!bCompilationFinalized)
526     Возвращает false
531 Цикл — for(TLinkedList<FShaderType*>::TIterator ShaderTypeIt(FShaderType::GetTypeList());ShaderTypeIt;ShaderTypeIt.Next())
534   Объявляет — const FComputeKernelShaderType* ShaderType = ShaderTypeIt->GetComputeKernelShaderType();
535   Если (ShaderType && !IsComputeKernelShaderComplete(InKernel, ShaderType, bSilent))
537     Возвращает false
541 Возвращает true
```

<a id="sym-601603"></a>

## FComputeKernelShaderMap::GetShaderList

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 544 · function

```
void FComputeKernelShaderMap::GetShaderList(TMap<FShaderId,TShaderRef<FShader>> & OutShaders) const
```

AST · строки 544–547

```
546 Вызывает GetContent()->GetShaderList(*this, 0u, OutShaders)
```

<a id="sym-601604"></a>

## FComputeKernelShaderMap::GetShaderList

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 549 · function

```
void FComputeKernelShaderMap::GetShaderList(TMap<FHashedName,TShaderRef<FShader>> & OutShaders) const
```

AST · строки 549–552

```
551 Вызывает GetContent()->GetShaderList(*this, OutShaders)
```

<a id="sym-601605"></a>

## FComputeKernelShaderMap::GetShaderPipelineList

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 554 · function

```
void FComputeKernelShaderMap::GetShaderPipelineList(TArray<FShaderPipelineRef> & OutShaderPipelines) const
```

AST · строки 554–557

```
556 Вызывает GetContent()->GetShaderPipelineList(*this, OutShaderPipelines, FShaderPipeline::EAll)
```

<a id="sym-601606"></a>

## FComputeKernelShaderMap::Register

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 562 · function

```
void FComputeKernelShaderMap::Register(EShaderPlatform InShaderPlatform)
```

AST · строки 562–574

```
564 Объявляет — FScopeLock Lock(&ShaderMapRegistryMutex);
565 Если (!bRegistered)
567   Вызывает INC_DWORD_STAT(STAT_Shaders_NumShaderMaps)
568   Записывает в bRegistered значение true
570 Объявляет — FComputeKernelShaderMap* Existing = GIdToComputeKernelShaderMap[GetShaderPlatform()].FindRef(GetContent()->ShaderMapId);
571 Вызывает checkf(Existing == nullptr || Existing == this, TEXT("ComputeKernel shader map collision for id %s"), *GetContent()->FriendlyName)
573 Вызывает GIdToComputeKernelShaderMap[GetShaderPlatform()].Add(GetContent()->ShaderMapId, this)
```

<a id="sym-601607"></a>

## FComputeKernelShaderMap::AddRef

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 576 · function

```
void FComputeKernelShaderMap::AddRef()
```

AST · строки 576–581

```
578 Объявляет — FScopeLock Lock(&ShaderMapRegistryMutex);
579 Вызывает check(!bDeletedThroughDeferredCleanup)
580 Вызывает FPlatformAtomics::InterlockedIncrement(&NumRefs)
```

<a id="sym-601608"></a>

## FComputeKernelShaderMap::Release

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 583 · function

```
void FComputeKernelShaderMap::Release()
```

AST · строки 583–609

```
585 Объявляет — bool bShouldBeginCleanup = false;
587 Объявляет — FScopeLock Lock(&ShaderMapRegistryMutex);
588 Вызывает check(NumRefs > 0)
589 Если (FPlatformAtomics::InterlockedDecrement(&NumRefs) == 0)
591   Если (bRegistered)
593     Вызывает DEC_DWORD_STAT(STAT_Shaders_NumShaderMaps)
594     Вызывает GIdToComputeKernelShaderMap[GetShaderPlatform()].Remove(GetContent()->ShaderMapId)
595     Записывает в bRegistered значение false
598   Вызывает check(!bDeletedThroughDeferredCleanup)
599   Записывает в bDeletedThroughDeferredCleanup значение true
600   Записывает в bShouldBeginCleanup значение true
604 Если (bShouldBeginCleanup)
607   Вызывает BeginCleanup(this)
```

<a id="sym-601609"></a>

## FComputeKernelShaderMap::FComputeKernelShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 611 · function

```
FComputeKernelShaderMap::FComputeKernelShaderMap()
```

AST · строки 611–621

```
611 Инициализирует — : CompilingId(1), NumRefs(0), bDeletedThroughDeferredCleanup(false), bRegistered(false), bCompilationFinalized(true), bCompiledSuccessfully(true), bIsPersistent(true)
620 Вызывает checkSlow(IsInGameThread() || IsAsyncLoading())
```

<a id="sym-601610"></a>

## FComputeKernelShaderMap::~FComputeKernelShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 623 · function

```
FComputeKernelShaderMap::~FComputeKernelShaderMap()
```

AST · строки 623–628

```
625 Вызывает checkSlow(IsInGameThread() || IsAsyncLoading())
626 Вызывает check(bDeletedThroughDeferredCleanup)
627 Вызывает check(!bRegistered)
```

<a id="sym-601611"></a>

## FComputeKernelShaderMap::Serialize

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 630 · function

```
bool FComputeKernelShaderMap::Serialize(FArchive & Ar)
```

AST · строки 630–637

```
635 Объявляет — FShaderSerializeContext Ctx(Ar);
636 Возвращает Super::Serialize(Ctx)
```

<a id="sym-601612"></a>

## FComputeKernelShaderMap::RemovePending

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShaderMap.cpp, строка 641 · function

```
void FComputeKernelShaderMap::RemovePending(FComputeKernelResource * InKernel)
```

AST · строки 641–661

```
643 Вызывает check(IsInGameThread())
645 Объявляет — TArray<uint32> RemovedCompilingIds;
646 Цикл — for (TMap<TRefCountPtr<FComputeKernelShaderMap>, TArray<FComputeKernelResource*> >::TIterator It(ComputeKernelShaderMapsBeingCompiled); It; ++It)
648   Объявляет — TArray<FComputeKernelResource*>& Kernels = It.Value();
649   Объявляет — int32 Result = Kernels.Remove(InKernel);
650   Если (Result)
652     Вызывает RemovedCompilingIds.Add(It.Key()->CompilingId)
656 Перебор — for (uint32 CompilingIdToRemove : RemovedCompilingIds)
658   Вызывает InKernel->RemoveOutstandingCompileId(CompilingIdToRemove)
659   Вызывает InKernel->NotifyCompilationFinished(FString::Printf(TEXT("%s: Removing compilation."), *InKernel->GetFriendlyName()))
```

<a id="sym-601613"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 25 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FComputeKernelCompilationOutput)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-601614"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 26 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FComputeKernelShaderMapId)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-601615"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 27 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FComputeKernelShaderMapContent)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-601616"></a>

## FComputeKernelResource::FComputeKernelResource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 29 · function

```
FComputeKernelResource::FComputeKernelResource()
```

AST · строки 29–33

```
30 Инициализирует — : bContainsInlineShaders(false) , bLoadedCookedShaderMapId(false)
32 Пустое тело функции.
```

<a id="sym-601617"></a>

## FComputeKernelResource::~FComputeKernelResource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 35 · function

```
FComputeKernelResource::~FComputeKernelResource()
```

AST · строки 35–40

```
37 Ветка препроцессора — #if WITH_EDITOR
38   Вызывает FComputeKernelShaderMap::RemovePending(this)
```

<a id="sym-601618"></a>

## FComputeKernelResource::SetupShaderCompilationEnvironment

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 44 · function

```
void FComputeKernelResource::SetupShaderCompilationEnvironment(EShaderPlatform InPlatform,FShaderCompilerEnvironment & OutEnvironment) const
```

AST · строки 44–53

```
46 Перебор — for (FComputeKernelDefinition const& Define : ShaderDefinitionSet->Defines)
48   Вызывает OutEnvironment.SetDefine(*Define.Symbol, *Define.Define)
51 Вызывает OutEnvironment.IncludeVirtualPathToContentsMap.Append(AdditionalSources)
52 Вызывает OutEnvironment.IncludeVirtualPathToContentsMap.Append(GeneratedSources)
```

<a id="sym-601619"></a>

## FComputeKernelResource::ShouldCache

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 56 · function

```
bool FComputeKernelResource::ShouldCache(EShaderPlatform InPlatform,const FShaderType * InShaderType) const
```

AST с фрагментами · строки 56–60

```
58 Вызывает check(InShaderType->GetComputeKernelShaderType())
59 Возвращает ComputeFramework::IsSupported(InPlatform)
```

<a id="sym-601620"></a>

## FComputeKernelResource::NotifyCompilationFinished

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 62 · function

```
void FComputeKernelResource::NotifyCompilationFinished(FString const & ResultMessage)
```

AST · строки 62–70

```
64 Вызывает UE_LOGF(LogComputeFramework, Log, "%ls", *ResultMessage)
65 Объявляет — FComputeKernelCompileMessage Message;
66 Записывает в Message.Type значение FComputeKernelCompileMessage::EMessageType::Info
67 Записывает в Message.Text значение ResultMessage
68 Вызывает CompilationResults.Messages.Add(Message)
69 Вызывает OnCompilationCompleteDelegate.ExecuteIfBound(this)
```

<a id="sym-601621"></a>

## FComputeKernelResource::CancelCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 73 · function

```
void FComputeKernelResource::CancelCompilation()
```

AST · строки 73–90

```
75 Если (IsInGameThread())
77   Объявляет — TArray<int32> ShaderMapIdsToFinish;
78   Вызывает GetShaderMapIDsWithUnfinishedCompilation(ShaderMapIdsToFinish)
79   Вызывает GComputeKernelShaderCompilationManager.CancelCompilation(*GetFriendlyName(), ShaderMapIdsToFinish)
81   Вызывает FComputeKernelShaderMap::RemovePending(this)
82   Вызывает OutstandingCompileShaderMapIds.Empty()
84   Если (!ShaderMapIdsToFinish.IsEmpty())
86     Объявляет — FString Message = FString::Printf(TEXT("%s: Compilation cancelled."), *GetFriendlyName());
87     Вызывает NotifyCompilationFinished(Message)
```

<a id="sym-601622"></a>

## FComputeKernelResource::RemoveOutstandingCompileId

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 93 · function

```
void FComputeKernelResource::RemoveOutstandingCompileId(const int32 InOldOutstandingCompileShaderMapId)
```

AST · строки 93–99

```
95 Если (0 <= OutstandingCompileShaderMapIds.Remove(InOldOutstandingCompileShaderMapId))
97   Вызывает UE_LOGF(LogComputeFramework, Verbose, "RemoveOutstandingCompileId %p %d", this, InOldOutstandingCompileShaderMapId)
```

<a id="sym-601623"></a>

## FComputeKernelResource::Invalidate

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 101 · function

```
void FComputeKernelResource::Invalidate()
```

AST · строки 101–107

```
103 Ветка препроцессора — #if WITH_EDITOR
104   Вызывает CancelCompilation()
106 Вызывает ReleaseShaderMap()
```

<a id="sym-601624"></a>

## FComputeKernelResource::IsSame

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 109 · function

```
bool FComputeKernelResource::IsSame(const FComputeKernelShaderMapId & InIdentifier) const
```

AST · строки 109–114

```
111 Возвращает InIdentifier.ShaderCodeHash == ShaderCodeHash && InIdentifier.FeatureLevel == FeatureLevel
```

<a id="sym-601625"></a>

## FComputeKernelResource::GetDependentShaderTypes

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 116 · function

```
void FComputeKernelResource::GetDependentShaderTypes(EShaderPlatform InPlatform,TArray<FShaderType * > & OutShaderTypes) const
```

AST · строки 116–129

```
118 Цикл — for (TLinkedList<FShaderType*>::TIterator ShaderTypeIt(FShaderType::GetTypeList()); ShaderTypeIt; ShaderTypeIt.Next())
120   Объявляет — FComputeKernelShaderType* ShaderType = ShaderTypeIt->GetComputeKernelShaderType();
122   Если ( ShaderType && ShaderType->ShouldCache(InPlatform, this) && ShouldCache(InPlatform, ShaderType) )
124     Вызывает OutShaderTypes.Add(ShaderType)
128 Вызывает OutShaderTypes.Sort(FCompareShaderTypes())
```

<a id="sym-601626"></a>

## FComputeKernelResource::GetShaderMapId

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 131 · function

```
void FComputeKernelResource::GetShaderMapId(EShaderPlatform InPlatform,const ITargetPlatform * TargetPlatform,FComputeKernelShaderMapId & OutId) const
```

AST · строки 131–162

```
133 Если (bLoadedCookedShaderMapId)
135   Записывает в OutId значение CookedShaderMapId
137 Иначе
139   Объявляет — TArray<FShaderType*> ShaderTypes;
140   Вызывает GetDependentShaderTypes(InPlatform, ShaderTypes)
142   Записывает в OutId.FeatureLevel значение GetFeatureLevel()
143   Записывает в OutId.ShaderCodeHash значение ShaderCodeHash
144   Ветка препроцессора — #if WITH_EDITOR
145     Вызывает OutId.SetShaderDependencies(ShaderTypes, InPlatform)
146     Если (TargetPlatform)
148       Вызывает OutId.LayoutParams.InitializeForPlatform(TargetPlatform->IniPlatformName(), TargetPlatform->HasEditorOnlyData())
150     Иначе
152       Вызывает OutId.LayoutParams.InitializeForCurrent()
154     Ветка препроцессора — #else
155       Если (TargetPlatform != nullptr)
157         Вызывает UE_LOGF(LogComputeFramework, Error, "FComputeKernelResource::GetShaderMapId: TargetPlatform is not null, but a cooked executable cannot target platforms other than its own.")
159       Вызывает OutId.LayoutParams.InitializeForCurrent()
```

<a id="sym-601627"></a>

## FComputeKernelResource::ReleaseShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 164 · function

```
void FComputeKernelResource::ReleaseShaderMap()
```

AST · строки 164–177

```
166 Если (GameThreadShaderMap)
168   Записывает в GameThreadShaderMap значение nullptr
170   Объявляет — FComputeKernelResource* Kernel = this;
171   Вызывает ENQUEUE_RENDER_COMMAND(ReleaseShaderMap)( [Kernel](FRHICommandListImmediate& RHICmdList) { Kernel->SetRenderingThreadShaderMap(nullptr); })
```

<a id="sym-601628"></a>

## FComputeKernelResource::ReleaseShaderMap::__anonc41e71cd0102

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 173 · function

```
FComputeKernelResource::ReleaseShaderMap::__anonc41e71cd0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — [Kernel]
174 Вызывает Kernel->SetRenderingThreadShaderMap(nullptr)
```

<a id="sym-601629"></a>

## FComputeKernelResource::DiscardShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 179 · function

```
void FComputeKernelResource::DiscardShaderMap()
```

AST · строки 179–183

```
181 Вызывает check(RenderingThreadShaderMap == nullptr)
182 Записывает в GameThreadShaderMap значение nullptr
```

<a id="sym-601630"></a>

## FComputeKernelResource::SerializeShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 185 · function

```
void FComputeKernelResource::SerializeShaderMap(FArchive & Ar)
```

AST · строки 185–233

```
187 Объявляет — bool bCooked = Ar.IsCooking();
188 Операция — Ar << bCooked
190 Если (FPlatformProperties::RequiresCookedData() && !bCooked && Ar.IsLoading())
192   Вызывает UE_LOGF(LogComputeFramework, Fatal, "This platform requires cooked packages, and shaders were not cooked into this kernel %ls.", *GetFriendlyName())
195 Если (bCooked)
197   Если (Ar.IsCooking())
199     Ветка препроцессора — #if WITH_EDITOR
200       Вызывает FinishCompilation()
202       Объявляет — bool bValid = GameThreadShaderMap != nullptr && GameThreadShaderMap->CompiledSuccessfully();
203       Операция — Ar << bValid
205       Если (bValid)
207         Вызывает GameThreadShaderMap->AssociateWithAsset(AssetPath)
209         Вызывает GameThreadShaderMap->Serialize(Ar)
213   Иначе
215     Объявляет — bool bValid = false;
216     Операция — Ar << bValid
218     Если (bValid)
220       Объявляет — TRefCountPtr<FComputeKernelShaderMap> LoadedShaderMap = new FComputeKernelShaderMap();
221       Объявляет — bool bSuccessfullyLoaded = LoadedShaderMap->Serialize(Ar);
225       Если (bSuccessfullyLoaded && FApp::CanEverRender())
227         Записывает в GameThreadShaderMap значение RenderingThreadShaderMap = LoadedShaderMap
228         Вызывает GameThreadShaderMap->GetResource()->SetOwnerName(GetOwnerFName())
```

<a id="sym-601631"></a>

## FComputeKernelResource::SetupResource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 235 · function

```
void FComputeKernelResource::SetupResource(ERHIFeatureLevel::Type InFeatureLevel,FString const & InFriendlyName,FString const & InShaderEntryPoint,FString const & InShaderHashKey,FString const & InShaderSource,TMap<FString,FString> const & InAdditionalSources,TMap<FString,FString> const & InGeneratedSources,TSharedPtr<FComputeKernelDefinitionSet> & InShaderDefinitionSet,TSharedPtr<FComputeKernelPermutationVector> & InShaderPermutationVector,TUniquePtr<FShaderParametersMetadataAllocations> & InShaderParameterMetadataAllocations,FShaderParametersMetadata * InShaderParameterMetadata,FName const & InAssetPath)
```

AST · строки 235–263

```
250 Записывает в FeatureLevel значение InFeatureLevel
251 Записывает в FriendlyName значение InFriendlyName
252 Записывает в ShaderEntryPoint значение InShaderEntryPoint
253 Записывает в ShaderCodeHash значение GetTypeHash(InShaderHashKey)
254 Записывает в ShaderSource значение InShaderSource
255 Записывает в AdditionalSources значение InAdditionalSources
256 Записывает в GeneratedSources значение InGeneratedSources
257 Записывает в ShaderDefinitionSet значение InShaderDefinitionSet
258 Записывает в ShaderPermutationVector значение InShaderPermutationVector
259 Записывает в ShaderParameterMetadataAllocations значение MoveTemp(InShaderParameterMetadataAllocations)
260 Записывает в ShaderParameterMetadata значение InShaderParameterMetadata
261 Вызывает CompilationResults.Messages.Reset()
262 Записывает в AssetPath значение InAssetPath
```

<a id="sym-601632"></a>

## FComputeKernelResource::GetNumPermutations

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 265 · function

```
int32 FComputeKernelResource::GetNumPermutations() const
```

AST · строки 265–270

```
269 Возвращает ShaderPermutationVector.IsValid() ? 1 << ShaderPermutationVector->BitCount : 1
```

<a id="sym-601633"></a>

## FComputeKernelResource::SetupCompileEnvironment

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 273 · function

```
void FComputeKernelResource::SetupCompileEnvironment(int32 InPermutationId,FShaderCompilerEnvironment & OutShaderEnvironment) const
```

AST · строки 273–286

```
275 Перебор — for (TPair<FString, uint32> const& Permutation : ShaderPermutationVector->Permutations)
277   Объявляет — FComputeKernelPermutationVector::FPermutationBits PermutationBits;
278   Записывает в PermutationBits.PackedValue значение Permutation.Value
279   Объявляет — const uint32 Mask = (1 << FMath::CeilLogTwo(PermutationBits.NumValues)) - 1;
280   Объявляет — const uint32 Value = (InPermutationId >> PermutationBits.BitIndex) & Mask;
281   Если (Value > 0 && Value < PermutationBits.NumValues)
283     Вызывает OutShaderEnvironment.SetDefine(*Permutation.Key, Value)
```

<a id="sym-601634"></a>

## FComputeKernelResource::SetRenderingThreadShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 289 · function

```
void FComputeKernelResource::SetRenderingThreadShaderMap(FComputeKernelShaderMap * InShaderMap)
```

AST · строки 289–293

```
291 Вызывает check(IsInRenderingThread())
292 Записывает в RenderingThreadShaderMap значение InShaderMap
```

<a id="sym-601635"></a>

## FComputeKernelResource::IsCompilationFinished

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 295 · function

```
bool FComputeKernelResource::IsCompilationFinished() const
```

AST · строки 295–303

```
297 Объявляет — bool bRet = GameThreadShaderMap && GameThreadShaderMap.IsValid() && GameThreadShaderMap->IsCompilationFinalized();
298 Если (OutstandingCompileShaderMapIds.Num() == 0)
300   Возвращает true
302 Возвращает bRet
```

<a id="sym-601636"></a>

## FComputeKernelResource::CacheShaders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 305 · function

```
bool FComputeKernelResource::CacheShaders(EShaderPlatform InPlatform,const ITargetPlatform * TargetPlatform,bool bApplyCompletedShaderMapForRendering,bool bSynchronous)
```

AST · строки 305–310

```
307 Объявляет — FComputeKernelShaderMapId ShaderMapId;
308 Вызывает GetShaderMapId(InPlatform, TargetPlatform, ShaderMapId)
309 Возвращает CacheShaders(ShaderMapId, InPlatform, bApplyCompletedShaderMapForRendering, bSynchronous)
```

<a id="sym-601637"></a>

## FComputeKernelResource::CacheShaders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 312 · function

```
bool FComputeKernelResource::CacheShaders(const FComputeKernelShaderMapId & InShaderMapId,EShaderPlatform InPlatform,bool bApplyCompletedShaderMapForRendering,bool bSynchronous)
```

AST с фрагментами · строки 312–416

```
314 Объявляет — bool bSucceeded = false;
317 Если (bContainsInlineShaders)
319   Объявляет — TRefCountPtr<FComputeKernelShaderMap> ExistingShaderMap;
321   Если (GameThreadShaderMap)
325     Записывает в ExistingShaderMap значение FComputeKernelShaderMap::FindId(GameThreadShaderMap->GetShaderMapId(), InPlatform)
329   Если (ExistingShaderMap)
331     Записывает в GameThreadShaderMap значение ExistingShaderMap
333   Иначе
333     Если (GameThreadShaderMap)
336       Вызывает GameThreadShaderMap->Register(InPlatform)
339 Иначе
342   Записывает в GameThreadShaderMap значение FComputeKernelShaderMap::FindId(InShaderMapId, InPlatform)
345   Если ((!GameThreadShaderMap || !GameThreadShaderMap->IsComplete(this, true)) && !FPlatformProperties::RequiresCookedData())
347     Ветка препроцессора — #if WITH_EDITOR
348       Вызывает FComputeKernelShaderMap::LoadFromDerivedDataCache(this, InShaderMapId, InPlatform, GameThreadShaderMap)
349       Если (GameThreadShaderMap == nullptr || !GameThreadShaderMap->IsValid())
351         Вызывает UE_LOGF(LogComputeFramework, Log, "Loading shader for kernel %ls from DDC failed. Shader needs recompile.", *GetFriendlyName())
358 Объявляет — bool bAssumeShaderMapIsComplete = false;
359 Ветка препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
360   Записывает в bAssumeShaderMapIsComplete значение (bContainsInlineShaders || FPlatformProperties::RequiresCookedData())
363 Ветка препроцессора — #if WITH_EDITOR
364   Если (GameThreadShaderMap && GameThreadShaderMap->TryToAddToExistingCompilationTask(this))
366     Вызывает OutstandingCompileShaderMapIds.AddUnique(GameThreadShaderMap->GetCompilingId())
367     Вызывает UE_LOGF(LogComputeFramework, Verbose, "CacheShaders AddUniqueExisting %p %d", this, GameThreadShaderMap->GetCompilingId())
369     Записывает в GameThreadShaderMap значение nullptr
370     Записывает в bSucceeded значение true
372   Фрагмент с неоднозначным синтаксисом — else
374 Если (!GameThreadShaderMap || !(bAssumeShaderMapIsComplete || GameThreadShaderMap->IsComplete(this, false)))
376   Если (bContainsInlineShaders || FPlatformProperties::RequiresCookedData())
378     Вызывает UE_LOGF(LogComputeFramework, Log, "Can't compile %ls with cooked content!", *GetFriendlyName())
379     Записывает в GameThreadShaderMap значение nullptr
381   Иначе
383     Ветка препроцессора — #if WITH_EDITOR
384       Вызывает UE_LOGF(LogComputeFramework, Log, "%ls cached shader map for kernel %ls, compiling.", GameThreadShaderMap ? TEXT("Incomplete") : TEXT("Missing"), *GetFriendlyName())
388       Записывает в bSucceeded значение BeginCompileShaderMap(InShaderMapId, InPlatform, GameThreadShaderMap, bApplyCompletedShaderMapForRendering, bSynchronous)
391     Если (!bSucceeded)
393       Записывает в GameThreadShaderMap значение nullptr
397 Иначе
399   Объявляет — const FString ShaderFormatName = FDataDrivenShaderPlatformInfo::GetShaderFormat(InPlatform).ToString();
400   Вызывает NotifyCompilationFinished(FString::Printf(TEXT("%s: Loaded %s shaders from DDC."), *GetFriendlyName(), *ShaderFormatName))
401   Записывает в bSucceeded значение true
404 Если (bApplyCompletedShaderMapForRendering)
406   Объявляет — FComputeKernelResource* Kernel = this;
407   Объявляет — FComputeKernelShaderMap* LoadedShaderMap = GameThreadShaderMap;
408   Вызывает ENQUEUE_RENDER_COMMAND(FSetShaderMapOnComputeKernel)( [Kernel, LoadedShaderMap](FRHICommandListImmediate& RHICmdList) { Kernel->SetRenderingThreadShaderMap(LoadedShaderMap); })
415 Возвращает bSucceeded
```

<a id="sym-601638"></a>

## FComputeKernelResource::CacheShaders::__anonc41e71cd0202

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 410 · function

```
FComputeKernelResource::CacheShaders::__anonc41e71cd0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 410–412

```
409 Захват лямбды — [Kernel, LoadedShaderMap]
411 Вызывает Kernel->SetRenderingThreadShaderMap(LoadedShaderMap)
```

<a id="sym-601639"></a>

## FComputeKernelResource::CacheInlineShaders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 418 · function

```
bool FComputeKernelResource::CacheInlineShaders(EShaderPlatform InPlatform)
```

AST · строки 418–421

```
420 Возвращает bContainsInlineShaders && CacheShaders(InPlatform, nullptr, true, true)
```

<a id="sym-601640"></a>

## FComputeKernelResource::FinishCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 424 · function

```
void FComputeKernelResource::FinishCompilation()
```

AST · строки 424–444

```
426 Объявляет — TArray<int32> ShaderMapIdsToFinish;
427 Вызывает GetShaderMapIDsWithUnfinishedCompilation(ShaderMapIdsToFinish)
429 Если (ShaderMapIdsToFinish.Num() > 0)
431   Цикл — for (int32 i = 0; i < ShaderMapIdsToFinish.Num(); i++)
433     Вызывает UE_LOGF(LogComputeFramework, Verbose, "FinishCompilation()[%d] %ls id %d!", i, *GetFriendlyName(), ShaderMapIdsToFinish[i])
437   Вызывает GComputeKernelShaderCompilationManager.FinishCompilation(*GetFriendlyName(), ShaderMapIdsToFinish)
440   Объявляет — TArray<int32> ShaderMapIdsToFinish2;
441   Вызывает GetShaderMapIDsWithUnfinishedCompilation(ShaderMapIdsToFinish2)
442   Вызывает ensure(ShaderMapIdsToFinish2.Num() == 0)
```

<a id="sym-601641"></a>

## FComputeKernelResource::GetShader

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 447 · function

```
TShaderRef<FComputeKernelShader> FComputeKernelResource::GetShader(int32 PermutationId) const
```

AST · строки 447–455

```
449 Вызывает check(!GIsThreadedRendering || !IsInGameThread())
450 Если (!GIsEditor || RenderingThreadShaderMap)
452   Возвращает RenderingThreadShaderMap->GetShader<FComputeKernelShader>(PermutationId)
454 Возвращает TShaderRef<FComputeKernelShader>()
```

<a id="sym-601642"></a>

## FComputeKernelResource::GetShaderGameThread

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 457 · function

```
TShaderRef<FComputeKernelShader> FComputeKernelResource::GetShaderGameThread(int32 PermutationId) const
```

AST · строки 457–464

```
459 Если (GameThreadShaderMap)
461   Возвращает GameThreadShaderMap->GetShader<FComputeKernelShader>(PermutationId)
463 Возвращает TShaderRef<FComputeKernelShader>()
```

<a id="sym-601643"></a>

## FComputeKernelResource::GetShaderMapIDsWithUnfinishedCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 467 · function

```
void FComputeKernelResource::GetShaderMapIDsWithUnfinishedCompilation(TArray<int32> & OutShaderMapIds)
```

AST · строки 467–478

```
470 Если (GameThreadShaderMap && GameThreadShaderMap.IsValid() && !GameThreadShaderMap->IsCompilationFinalized())
472   Вызывает OutShaderMapIds.Add(GameThreadShaderMap->GetCompilingId())
474 Иначе
474   Если (OutstandingCompileShaderMapIds.Num() != 0)
476     Вызывает OutShaderMapIds.Append(OutstandingCompileShaderMapIds)
```

<a id="sym-601644"></a>

## FComputeKernelResource::BeginCompileShaderMap

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 488 · function

```
bool FComputeKernelResource::BeginCompileShaderMap(const FComputeKernelShaderMapId & InShaderMapId,EShaderPlatform InPlatform,TRefCountPtr<FComputeKernelShaderMap> & OutShaderMap,bool bApplyCompletedShaderMapForRendering,bool bSynchronous)
```

AST с фрагментами · строки 488–520

```
490 Объявляет — bool bSuccess = false;
492 Фрагмент с неоднозначным синтаксисом — STAT(double ComputeKernelCompileTime = 0)
492 Операция — ;
494 Вызывает SCOPE_SECONDS_COUNTER(ComputeKernelCompileTime)
496 Объявляет — TRefCountPtr<FComputeKernelShaderMap> NewShaderMap = new FComputeKernelShaderMap();
499 Объявляет — TRefCountPtr<FSharedShaderCompilerEnvironment> Environment = new FSharedShaderCompilerEnvironment();
502 Объявляет — FComputeKernelCompilationOutput CompilationOutput;
503 Вызывает NewShaderMap->Compile(this, InShaderMapId, Environment, CompilationOutput, InPlatform, bSynchronous, bApplyCompletedShaderMapForRendering)
505 Если (bSynchronous)
508   Записывает в OutShaderMap значение NewShaderMap->CompiledSuccessfully() ? NewShaderMap : nullptr
510 Иначе
512   Вызывает UE_LOGF(LogComputeFramework, Verbose, "BeginCompileShaderMap AddUnique %p %d", this, NewShaderMap->GetCompilingId())
513   Вызывает OutstandingCompileShaderMapIds.AddUnique(NewShaderMap->GetCompilingId())
516   Записывает в OutShaderMap значение nullptr
519 Возвращает true
```

<a id="sym-601645"></a>

## FComputeKernelShaderMapId::SetShaderDependencies

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 522 · function

```
void FComputeKernelShaderMapId::SetShaderDependencies(const TArray<FShaderType * > & InShaderTypes,EShaderPlatform InShaderPlatform)
```

AST · строки 522–537

```
524 Если (!FPlatformProperties::RequiresCookedData())
526   Перебор — for (FShaderType* ShaderType : InShaderTypes)
528     Если (ShaderType != nullptr)
530       Объявляет — FShaderTypeDependency Dependency;
531       Записывает в Dependency.ShaderTypeName значение ShaderType->GetHashedName()
532       Записывает в Dependency.SourceHash значение ShaderType->GetSourceHash(InShaderPlatform)
533       Вызывает ShaderTypeDependencies.Add(Dependency)
```

<a id="sym-601646"></a>

## FComputeKernelShaderMapId::ContainsShaderType

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelShared.cpp, строка 541 · function

```
bool FComputeKernelShaderMapId::ContainsShaderType(const FShaderType * ShaderType) const
```

AST · строки 541–552

```
543 Цикл — for (int32 TypeIndex = 0; TypeIndex < ShaderTypeDependencies.Num(); TypeIndex++)
545   Если (ShaderTypeDependencies[TypeIndex].ShaderTypeName == ShaderType->GetHashedName())
547     Возвращает true
551 Возвращает false
```

<a id="sym-601647"></a>

## StripRegexCharacters

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelSource.cpp, строка 10 · function

```
FString StripRegexCharacters(const FString & Input)
```

AST · строки 10–29

```
12 Объявляет — FString Result = Input;
13 Вызывает Result.ReplaceInline(TEXT("\\"), TEXT(""))
14 Вызывает Result.ReplaceInline(TEXT("."), TEXT(""))
15 Вызывает Result.ReplaceInline(TEXT("*"), TEXT(""))
16 Вызывает Result.ReplaceInline(TEXT("+"), TEXT(""))
17 Вызывает Result.ReplaceInline(TEXT("?"), TEXT(""))
18 Вызывает Result.ReplaceInline(TEXT("^"), TEXT(""))
19 Вызывает Result.ReplaceInline(TEXT("$"), TEXT(""))
20 Вызывает Result.ReplaceInline(TEXT("{"), TEXT(""))
21 Вызывает Result.ReplaceInline(TEXT("}"), TEXT(""))
22 Вызывает Result.ReplaceInline(TEXT("["), TEXT(""))
23 Вызывает Result.ReplaceInline(TEXT("]"), TEXT(""))
24 Вызывает Result.ReplaceInline(TEXT("("), TEXT(""))
25 Вызывает Result.ReplaceInline(TEXT(")"), TEXT(""))
26 Вызывает Result.ReplaceInline(TEXT("|"), TEXT(""))
27 Вызывает Result.ReplaceInline(TEXT("/"), TEXT(""))
28 Возвращает Result
```

<a id="sym-601648"></a>

## UComputeKernelSourceWithText::GetSource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeKernelSource.cpp, строка 31 · function

```
FString UComputeKernelSourceWithText::GetSource() const
```

AST · строки 31–72

```
33 Объявляет — const FString StrippedEntryPoint = StripRegexCharacters(EntryPoint);
34 Если (StrippedEntryPoint.IsEmpty())
36   Возвращает SourceText
40 Объявляет — const FRegexPattern Pattern(FString::Printf(TEXT(R"(\b%s\b\s*\()"), *StrippedEntryPoint));
42 Объявляет — TArray<FString> Lines;
43 Вызывает SourceText.ParseIntoArrayLines(Lines)
44 Цикл — for (int32 LineIndex = 0; LineIndex < Lines.Num(); ++LineIndex)
46   Объявляет — FRegexMatcher Matcher(Pattern, Lines[LineIndex]);
47   Если (!Matcher.FindNext())
49     Переходит к следующей итерации — continue;
52   Объявляет — int32 PrevLineIndex = LineIndex - 1;
53   Цикл с условием — while (PrevLineIndex >= 0 && Lines[PrevLineIndex].TrimStartAndEnd().IsEmpty())
55     Операция — --PrevLineIndex
59   Объявляет — const bool bHasNumThreads = PrevLineIndex >= 0 && Lines[PrevLineIndex].TrimStartAndEnd().StartsWith(TEXT("[numthreads"), ESearchCase::IgnoreCase);
60   Если (bHasNumThreads)
62     Выходит из ближайшего цикла или switch — break;
66   Объявляет — const FString NumThreads = FString::Printf(TEXT("[numthreads(%d, %d, %d)]\n"), GroupSize.X, GroupSize.Y, GroupSize.Z);
67   Вызывает Lines.Insert(NumThreads, LineIndex)
68   Возвращает FString::Join(Lines, TEXT("\n"))
71 Возвращает SourceText
```

<a id="sym-601649"></a>

## ParametrizedAddParm

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeMetadataBuilder.cpp, строка 9 · function

```
void ParametrizedAddParm(FShaderParametersMetadataBuilder & InOutBuilder,const TCHAR * InName)
```

AST · строки 9–12

```
11 Вызывает InOutBuilder.AddParam<T>(InName)
```

<a id="sym-601650"></a>

## ComputeFramework::AddParamForType

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeMetadataBuilder.cpp, строка 14 · function

```
void ComputeFramework::AddParamForType(FShaderParametersMetadataBuilder & InOutBuilder,TCHAR const * InName,FShaderValueTypeHandle const & InValueType,TArray<FShaderParametersMetadata * > & OutNestedStructs)
```

AST · строки 14–61

```
16 Операция — using AddParamFuncType = TFunction<void(FShaderParametersMetadataBuilder&, const TCHAR*)>;
18 Объявляет — static TMap<FShaderValueType, AddParamFuncType> AddParamFuncs = { {*FShaderValueType::Get(EShaderFundamentalType::Bool), &ParametrizedAddParm<bool>}, {*FShaderValueType::Get(EShaderFundamentalType::Int), &ParametrizedAddParm<int32>}, {*FShaderValueType::Get(EShaderFundamentalType::Int, 2), &ParametrizedAddParm<FIntPoint>}, {*FShaderValueType::Get(EShaderFundamentalType::Int, 3), &ParametrizedAddParm<FIntVector>}, {*FShaderValueType::Get(EShaderFundamentalType::Int, 4), &ParametrizedAddParm<FIntVector4>}, {*FShaderValueType::Get(EShaderFundamentalType::Uint), &ParametrizedAddParm<uint32>}, {*FShaderValueType::Get(EShaderFundamentalType::Uint, 2), &ParametrizedAddParm<FUintVector2>}, {*FShaderValueType::Get(EShaderFundamentalType::Uint, 4), &ParametrizedAddParm<FUintVector4>}, {*FShaderValueType::Get(EShaderFundamentalType::Float), &ParametrizedAddParm<float>}, {*FShaderValueType::Get(EShaderFundamentalType::Float, 2), &ParametrizedAddParm<FVector2f>}, {*FShaderValueType::Get(EShaderFundamentalType::Float, 3), &ParametrizedAddParm<FVector3f>}, {*FShaderValueType::Get(EShaderFundamentalType::Float, 4), &ParametrizedAddParm<FVector4f>}, {*FShaderValueType::Get(EShaderFundamentalType::Float, 4, 4), &ParametrizedAddParm<FMatrix44f>}, };
35 Объявляет — static TArray<FString> AllElementNames;
36 Если (InValueType->bIsDynamicArray)
39   Вызывает InOutBuilder.AddRDGBufferSRV(InName, TEXT("StructuredBuffer"))
41 Иначе
41   Если (InValueType->Type == EShaderFundamentalType::Struct)
43     Объявляет — FShaderParametersMetadataBuilder NestedStructBuilder;
45     Перебор — for (const FShaderValueType::FStructElement& Element : InValueType->StructElements)
47       Вызывает AllElementNames.Add(Element.Name.ToString())
48       Вызывает AddParamForType(NestedStructBuilder, *AllElementNames.Last(), Element.Type, OutNestedStructs)
51     Объявляет — FShaderParametersMetadata* ShaderParameterMetadata = NestedStructBuilder.Build(FShaderParametersMetadata::EUseCase::ShaderParameterStruct, InName);
53     Вызывает InOutBuilder.AddNestedStruct(InName, ShaderParameterMetadata)
55     Вызывает OutNestedStructs.Add(ShaderParameterMetadata)
57   Иначе
57     Если (const AddParamFuncType* Entry = AddParamFuncs.Find(*InValueType))
59       Вызывает (*Entry)(InOutBuilder, InName)
```

<a id="sym-601651"></a>

## ComputeFramework::FTypeMetaData::FTypeMetaData

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeMetadataBuilder.cpp, строка 63 · function

```
ComputeFramework::FTypeMetaData::FTypeMetaData(FShaderValueTypeHandle InType)
```

Границы Ctags · строки 63–72

```
65 Объявляет — FShaderParametersMetadataBuilder Builder;
66 Объявляет — TArray<FShaderParametersMetadata*> NestedStructs;
67 Вызывает AddParamForType(Builder, TEXT("Dummy"), InType, NestedStructs)
68 Объявляет — FShaderParametersMetadata* ShaderParameterMetadata = Builder.Build(FShaderParametersMetadata::EUseCase::ShaderParameterStruct, TEXT("Dummy"));
69 Записывает в Metadata значение ShaderParameterMetadata->GetMembers()[0].GetStructMetadata()
70 Вызывает AllocatedMetadatas.Add(ShaderParameterMetadata)
71 Вызывает AllocatedMetadatas.Append(NestedStructs)
```

<a id="sym-601652"></a>

## ComputeFramework::FTypeMetaData::~FTypeMetaData

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeMetadataBuilder.cpp, строка 74 · function

```
ComputeFramework::FTypeMetaData::~FTypeMetaData()
```

Границы Ctags · строки 74–80

```
76 Перебор — for (FShaderParametersMetadata* Allocated: AllocatedMetadatas)
78   Операция — delete Allocated
```

<a id="sym-601653"></a>

## FComputeFrameworkSystem::CreateWorkers

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeSystem.cpp, строка 8 · function

```
void FComputeFrameworkSystem::CreateWorkers(FSceneInterface const * InScene,TArray<IComputeTaskWorker * > & OutWorkers)
```

AST · строки 8–18

```
10 Объявляет — FComputeGraphTaskWorker* ComputeWorker = new FComputeGraphTaskWorker();
11 Вызывает ComputeWorkers.Add(InScene, ComputeWorker)
12 Вызывает OutWorkers.Add(ComputeWorker)
14 Если (UWorld* World = InScene->GetWorld())
16   Вызывает ViewExtensions.Add(InScene, FSceneViewExtensions::NewExtension<FComputeViewExtension>(World))
```

<a id="sym-601654"></a>

## FComputeFrameworkSystem::DestroyWorkers

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeSystem.cpp, строка 20 · function

```
void FComputeFrameworkSystem::DestroyWorkers(FSceneInterface const * InScene,TArray<IComputeTaskWorker * > & InOutWorkers)
```

AST · строки 20–35

```
22 Объявляет — FComputeGraphTaskWorker** Found = ComputeWorkers.Find(InScene);
23 Если (Found != nullptr)
25   Объявляет — int32 ArrayIndex = InOutWorkers.Find(*Found);
26   Если (ArrayIndex != INDEX_NONE)
28     Вызывает InOutWorkers.RemoveAtSwap(ArrayIndex, EAllowShrinking::No)
31   Вызывает ComputeWorkers.Remove(InScene)
34 Вызывает ViewExtensions.Remove(InScene)
```

<a id="sym-601655"></a>

## FComputeFrameworkSystem::GetComputeWorker

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeSystem.cpp, строка 37 · function

```
FComputeGraphTaskWorker * FComputeFrameworkSystem::GetComputeWorker(FSceneInterface const * InScene) const
```

AST · строки 37–41

```
39 Объявляет — FComputeGraphTaskWorker* const* Found = ComputeWorkers.Find(InScene);
40 Возвращает Found != nullptr ? *Found : nullptr
```

<a id="sym-601656"></a>

## FComputeViewExtension::FComputeViewExtension

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeViewExtension.cpp, строка 7 · function

```
FComputeViewExtension::FComputeViewExtension(const FAutoRegister & AutoReg,UWorld * InWorld)
```

AST · строки 7–10

```
8 Инициализирует — : FWorldSceneViewExtension(AutoReg, InWorld)
9 Пустое тело функции.
```

<a id="sym-601657"></a>

## FComputeViewExtension::PostTLASBuild_RenderThread

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeViewExtension.cpp, строка 12 · function

```
void FComputeViewExtension::PostTLASBuild_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

AST · строки 12–47

```
14 Объявляет — const TWeakObjectPtr<UWorld> WorldPtr = GetWorld();
15 Если (!WorldPtr.IsValid())
17   Завершает вызов без значения
20 Объявляет — const FSceneInterface* Scene = WorldPtr->Scene;
21 Если (!Scene)
23   Завершает вызов без значения
26 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = Scene->GetFeatureLevel();
28 Вызывает ComputeWorkers.Empty(ComputeWorkers.Num())
29 Вызывает Scene->GetComputeTaskWorkers(ComputeWorkers)
31 Перебор — for (IComputeTaskWorker* ComputeTaskWorker : ComputeWorkers)
33   Если (ComputeTaskWorker->HasWork(ComputeTaskExecutionGroup::PostTLASBuild))
35     Объявляет — FComputeContext Context { .GraphBuilder = GraphBuilder, .ExecutionGroupName = ComputeTaskExecutionGroup::PostTLASBuild, .FeatureLevel = FeatureLevel, .Scene = Scene, .View = &InView, };
44     Вызывает ComputeTaskWorker->SubmitWork(Context)
```

<a id="sym-601658"></a>

## FComputeViewExtension::GetFlags

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ComputeViewExtension.cpp, строка 49 · function

```
ESceneViewExtensionFlags FComputeViewExtension::GetFlags() const
```

AST · строки 49–68

```
51 Объявляет — const TWeakObjectPtr<UWorld> WorldPtr = GetWorld();
53 Если (const FSceneInterface* Scene = WorldPtr.IsValid() ? WorldPtr->Scene : nullptr)
55   Вызывает ComputeWorkers.Empty(ComputeWorkers.Num())
56   Вызывает Scene->GetComputeTaskWorkers(ComputeWorkers)
58   Перебор — for (IComputeTaskWorker* ComputeTaskWorker : ComputeWorkers)
60     Если (ComputeTaskWorker->HasWork(ComputeTaskExecutionGroup::PostTLASBuild))
62       Возвращает ESceneViewExtensionFlags::SubscribesToPostTLASBuild | ESceneViewExtensionFlags::RequiresHardwareInlineRayTracing
67 Возвращает ESceneViewExtensionFlags::None
```

<a id="sym-601659"></a>

## GetTypeHash

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 17 · function

```
uint32 GetTypeHash(const FShaderValueTypeHandle & InTypeHandle)
```

Возвращает результат GetTypeHash с аргументами *InTypeHandle.ValueTypePtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает GetTypeHash(*InTypeHandle.ValueTypePtr)
```

<a id="sym-601660"></a>

## HandleKeyFuncs::GetSetKey

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 24 · function

```
KeyInitType HandleKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 24–27

```
26 Возвращает Element
```

<a id="sym-601661"></a>

## HandleKeyFuncs::Matches

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 29 · function

```
bool HandleKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

AST · строки 29–33

```
32 Возвращает *A.ValueTypePtr == *B.ValueTypePtr
```

<a id="sym-601662"></a>

## HandleKeyFuncs::GetKeyHash

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 35 · function

```
uint32 HandleKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами *Key.ValueTypePtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetTypeHash(*Key.ValueTypePtr)
```

<a id="sym-601663"></a>

## FShaderValueTypeHandle::Serialize

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 45 · function

```
bool FShaderValueTypeHandle::Serialize(FArchive & Ar)
```

AST · строки 45–49

```
47 Операция — Ar << *this
48 Возвращает true
```

<a id="sym-601664"></a>

## FShaderValueType::Get

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 52 · function

```
FShaderValueTypeHandle FShaderValueType::Get(EShaderFundamentalType InType)
```

AST · строки 52–64

```
54 Если (InType == EShaderFundamentalType::Struct)
56   Возвращает {}
59 Объявляет — FShaderValueType ValueType;
60 Записывает в ValueType.Type значение InType
61 Записывает в ValueType.DimensionType значение EShaderFundamentalDimensionType::Scalar
63 Возвращает GetOrCreate(MoveTemp(ValueType))
```

<a id="sym-601665"></a>

## FShaderValueType::Get

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 66 · function

```
FShaderValueTypeHandle FShaderValueType::Get(EShaderFundamentalType InType,int32 InElemCount)
```

AST · строки 66–79

```
68 Если (InType == EShaderFundamentalType::Struct || InElemCount < 1 || InElemCount > 4)
70   Возвращает {}
73 Объявляет — FShaderValueType ValueType;
74 Записывает в ValueType.Type значение InType
75 Записывает в ValueType.DimensionType значение EShaderFundamentalDimensionType::Vector
76 Записывает в ValueType.VectorElemCount значение InElemCount
78 Возвращает GetOrCreate(MoveTemp(ValueType))
```

<a id="sym-601666"></a>

## FShaderValueType::Get

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 81 · function

```
FShaderValueTypeHandle FShaderValueType::Get(EShaderFundamentalType InType,int32 InRowCount,int32 InColumnCount)
```

AST · строки 81–97

```
83 Если (InType == EShaderFundamentalType::Struct || InRowCount < 1 || InRowCount > 4 || InColumnCount < 1 || InColumnCount > 4)
87   Возвращает {}
90 Объявляет — FShaderValueType ValueType;
91 Записывает в ValueType.Type значение InType
92 Записывает в ValueType.DimensionType значение EShaderFundamentalDimensionType::Matrix
93 Записывает в ValueType.MatrixRowCount значение InRowCount
94 Записывает в ValueType.MatrixColumnCount значение InColumnCount
96 Возвращает GetOrCreate(MoveTemp(ValueType))
```

<a id="sym-601667"></a>

## FShaderValueType::Get

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 99 · function

```
FShaderValueTypeHandle FShaderValueType::Get(FName InName,std::initializer_list<FStructElement> InStructElements)
```

AST · строки 99–137

```
103 Если (InName == NAME_None)
105   Возвращает {}
112 Объявляет — FShaderValueType ValueType;
113 Записывает в ValueType.Name значение InName
114 Записывает в ValueType.Type значение EShaderFundamentalType::Struct
115 Записывает в ValueType.DimensionType значение EShaderFundamentalDimensionType::Scalar
117 Перебор — for (const FStructElement &StructElement : InStructElements)
121   Если (StructElement.Type.ValueTypePtr == nullptr || StructElement.Type.ValueTypePtr->Type == EShaderFundamentalType::Struct)
124     Возвращает {}
127   Вызывает ValueType.StructElements.Add(StructElement)
131 Если (ValueType.StructElements.IsEmpty())
133   Возвращает {}
136 Возвращает GetOrCreate(MoveTemp(ValueType))
```

<a id="sym-601668"></a>

## FShaderValueType::Get

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 139 · function

```
FShaderValueTypeHandle FShaderValueType::Get(FName InName,const TArray<FStructElement> & InStructElements)
```

AST · строки 139–167

```
141 Если (InName == NAME_None)
143   Возвращает {}
150 Объявляет — FShaderValueType ValueType;
151 Записывает в ValueType.Name значение InName
152 Записывает в ValueType.Type значение EShaderFundamentalType::Struct
153 Записывает в ValueType.DimensionType значение EShaderFundamentalDimensionType::Scalar
155 Перебор — for (const FStructElement &StructElement : InStructElements)
157   Вызывает ValueType.StructElements.Add(StructElement)
161 Если (ValueType.StructElements.IsEmpty())
163   Возвращает {}
166 Возвращает GetOrCreate(MoveTemp(ValueType))
```

<a id="sym-601669"></a>

## FShaderValueType::MakeDynamicArrayType

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 169 · function

```
FShaderValueTypeHandle FShaderValueType::MakeDynamicArrayType(const FShaderValueTypeHandle & InElementType)
```

AST · строки 169–176

```
171 Объявляет — FShaderValueType Type = *InElementType;
173 Записывает в Type.bIsDynamicArray значение true
175 Возвращает GetOrCreate(MoveTemp(Type))
```

<a id="sym-601670"></a>

## FShaderValueType::FromString

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 178 · function

```
FShaderValueTypeHandle FShaderValueType::FromString(const FString & InTypeDecl)
```

AST · строки 178–239

```
180 Объявляет — static const FRegexPattern ValueTypeDeclPattern(TEXT(R"(\s*(bool|int|uint|float)((?:[1-4])|(?:[1-4]x[1-4]))?\s*)"));
184 Объявляет — FRegexMatcher Matcher(ValueTypeDeclPattern, InTypeDecl);
185 Если (!Matcher.FindNext())
187   Возвращает {}
190 Объявляет — FString FundamentalTypeStr = Matcher.GetCaptureGroup(1);
191 Объявляет — FString DimensionTypeStr = Matcher.GetCaptureGroup(2);
193 Объявляет — EShaderFundamentalType FundamentalType;
194 Если (FundamentalTypeStr == TEXT("bool"))
196   Записывает в FundamentalType значение EShaderFundamentalType::Bool
198 Иначе
198   Если (FundamentalTypeStr == TEXT("int"))
200     Записывает в FundamentalType значение EShaderFundamentalType::Int
202   Иначе
202     Если (FundamentalTypeStr == TEXT("uint"))
204       Записывает в FundamentalType значение EShaderFundamentalType::Uint
206     Иначе
206       Если (FundamentalTypeStr == TEXT("float"))
208         Записывает в FundamentalType значение EShaderFundamentalType::Float
210       Иначе
212         Возвращает {}
215 Если (DimensionTypeStr.Len() == 0)
217   Возвращает Get(FundamentalType)
219 Иначе
219   Если (DimensionTypeStr.Len() == 1)
221     Объявляет — int32 Dim = 0;
222     Если (FDefaultValueHelper::ParseInt(DimensionTypeStr, Dim))
224       Возвращает Get(FundamentalType, Dim)
227   Иначе
227     Если (DimensionTypeStr.Len() == 3)
229       Объявляет — int32 Row = 0, Col = 0;
230       Если (FDefaultValueHelper::ParseInt(DimensionTypeStr.Left(1), Row) && FDefaultValueHelper::ParseInt(DimensionTypeStr.Right(1), Col))
233         Возвращает Get(FundamentalType, Row, Col)
238 Возвращает {}
```

<a id="sym-601671"></a>

## FShaderValueType::GetOrCreate

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 242 · function

```
FShaderValueTypeHandle FShaderValueType::GetOrCreate(FShaderValueType && InValueType)
```

AST · строки 242–266

```
244 Объявляет — FShaderValueTypeHandle Handle;
245 Записывает в Handle.ValueTypePtr значение &InValueType
248 Объявляет — FReadScopeLock Lock(GloballyKnownValueTypesLock);
250 Если (FShaderValueTypeHandle* FoundHandle = GloballyKnownValueTypes.Find(Handle))
252   Возвращает *FoundHandle
256 Объявляет — FWriteScopeLock Lock(GloballyKnownValueTypesLock);
258 Если (FShaderValueTypeHandle* FoundHandle = GloballyKnownValueTypes.Find(Handle))
260   Возвращает *FoundHandle
263 Записывает в Handle.ValueTypePtr значение new FShaderValueType(MoveTemp(InValueType))
264 Вызывает GloballyKnownValueTypes.Add(Handle)
265 Возвращает Handle
```

<a id="sym-601672"></a>

## FShaderValueType::operator ==

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 268 · function

```
bool FShaderValueType::operator ==(const FShaderValueType & InOtherType) const
```

AST · строки 268–316

```
270 Если (Type != InOtherType.Type)
272   Возвращает false
275 Если (bIsDynamicArray != InOtherType.bIsDynamicArray)
277   Возвращает false
280 Если (Type == EShaderFundamentalType::Struct)
282   Если (Name != InOtherType.Name || StructElements.Num() != InOtherType.StructElements.Num())
284     Возвращает false
287   Цикл — for (int32 Index = 0; Index < StructElements.Num(); Index++)
289     Если (StructElements[Index] != InOtherType.StructElements[Index])
291       Возвращает false
295 Иначе
297   Если (DimensionType != InOtherType.DimensionType)
299     Возвращает false
302   Если (DimensionType == EShaderFundamentalDimensionType::Vector && VectorElemCount != InOtherType.VectorElemCount)
305     Возвращает false
307   Иначе
307     Если (DimensionType == EShaderFundamentalDimensionType::Matrix && (MatrixRowCount != InOtherType.MatrixRowCount || MatrixColumnCount != InOtherType.MatrixColumnCount))
311       Возвращает false
315 Возвращает true
```

<a id="sym-601673"></a>

## GetTypeHash

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 318 · function

```
uint32 GetTypeHash(const FShaderValueType & InShaderValueType)
```

AST · строки 318–349

```
320 Объявляет — uint32 Hash = GetTypeHash(int32(InShaderValueType.Type));
322 Если (InShaderValueType.Type == EShaderFundamentalType::Struct)
324   Записывает в Hash значение HashCombine(Hash, GetTypeHash(InShaderValueType.Name))
325   Записывает в Hash значение HashCombine(Hash, GetTypeHash(InShaderValueType.StructElements.Num()))
326   Перебор — for (const FShaderValueType::FStructElement& StructElement : InShaderValueType.StructElements)
328     Записывает в Hash значение HashCombine(Hash, GetTypeHash(StructElement.Name))
329     Записывает в Hash значение HashCombine(Hash, GetTypeHash(*StructElement.Type.ValueTypePtr))
332 Иначе
334   Записывает в Hash значение HashCombine(Hash, GetTypeHash(int32(InShaderValueType.DimensionType)))
336   Если (InShaderValueType.DimensionType == EShaderFundamentalDimensionType::Vector)
338     Записывает в Hash значение HashCombine(Hash, GetTypeHash(int32(InShaderValueType.VectorElemCount)))
340   Иначе
340     Если (InShaderValueType.DimensionType == EShaderFundamentalDimensionType::Matrix)
342       Записывает в Hash значение HashCombine(Hash, GetTypeHash(int32(InShaderValueType.MatrixRowCount)))
343       Записывает в Hash значение HashCombine(Hash, GetTypeHash(int32(InShaderValueType.MatrixColumnCount)))
347 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InShaderValueType.bIsDynamicArray))
348 Возвращает Hash
```

<a id="sym-601674"></a>

## FShaderValueType::ToString

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 351 · function

```
FString FShaderValueType::ToString(const FName & InStructTypeNameOverride) const
```

AST · строки 351–393

```
354 Объявляет — FString BaseName;
355 Выбор ветви — switch (Type)
357   Ветка EShaderFundamentalType::Bool
358     Записывает в BaseName значение "bool"
359     Выходит из ближайшего цикла или switch — break;
360   Ветка EShaderFundamentalType::Int
361     Записывает в BaseName значение "int"
362     Выходит из ближайшего цикла или switch — break;
363   Ветка EShaderFundamentalType::Uint
364     Записывает в BaseName значение "uint"
365     Выходит из ближайшего цикла или switch — break;
366   Ветка EShaderFundamentalType::Float
367     Записывает в BaseName значение "float"
368     Выходит из ближайшего цикла или switch — break;
370   Ветка EShaderFundamentalType::Struct
371     Записывает в BaseName значение (InStructTypeNameOverride != NAME_None) ? InStructTypeNameOverride.ToString() : Name.ToString()
372     Выходит из ближайшего цикла или switch — break;
375 Если (Type != EShaderFundamentalType::Struct)
377   Если (DimensionType == EShaderFundamentalDimensionType::Vector)
379     Вызывает BaseName.Appendf(TEXT("%d"), VectorElemCount)
381   Иначе
381     Если (DimensionType == EShaderFundamentalDimensionType::Matrix)
383       Вызывает BaseName.Appendf(TEXT("%dx%d"), MatrixRowCount, MatrixColumnCount)
387 Если (bIsDynamicArray)
389   Записывает в BaseName значение FString::Printf(TEXT("StructuredBuffer<%s>"), *BaseName)
392 Возвращает BaseName
```

<a id="sym-601675"></a>

## FShaderValueType::GetTypeDeclaration

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 395 · function

```
FString FShaderValueType::GetTypeDeclaration(const TMap<FName,FName> & InTypeNamesToReplace,bool bCommentPaddings) const
```

AST · строки 395–518

```
398 Если (Type != EShaderFundamentalType::Struct)
400   Возвращает {}
403 Объявляет — FShaderValueTypeHandle TypeHandle;
404 Записывает в TypeHandle.ValueTypePtr значение this
406 Если (bIsDynamicArray)
408   Объявляет — FShaderValueType ElementType = *this;
409   Записывает в ElementType.bIsDynamicArray значение false
410   Записывает в TypeHandle значение GetOrCreate(MoveTemp(ElementType))
413 Объявляет — ComputeFramework::FTypeMetaData TypeMetaData(TypeHandle);
414 Объявляет — const TArray<FShaderParametersMetadata::FMember>& MemberDatas = TypeMetaData.Metadata->GetMembers();
416 Если (!ensure(MemberDatas.Num() == StructElements.Num()))
418   Возвращает {}
422 Объявляет — TArray<int32> PadOffsets;
423 Вызывает PadOffsets.Reserve(MemberDatas.Num())
426 Объявляет — TArray<int32> MemberTotalSizes;
427 Вызывает MemberTotalSizes.Reserve(MemberDatas.Num())
429 Цикл — for (int32 Index = 0; Index < MemberDatas.Num(); Index++)
431   Если (Index + 1 < MemberDatas.Num())
433     Вызывает MemberTotalSizes.Add(MemberDatas[Index + 1].GetOffset() - MemberDatas[Index].GetOffset())
435   Иначе
437     Вызывает MemberTotalSizes.Add(TypeMetaData.Metadata->GetSize() - MemberDatas[Index].GetOffset())
441   Вызывает PadOffsets.Add(MemberDatas[Index].GetOffset())
445 Объявляет — TArray<int32> Pads;
446 Вызывает Pads.Reserve(MemberDatas.Num())
447 Цикл — for (int32 Index = 0; Index < StructElements.Num(); Index++)
449   Объявляет — const FStructElement& StructElement = StructElements[Index];
450   Объявляет — int32 InlineSize = 0;
451   Если (StructElement.Type->bIsDynamicArray)
454     Записывает в InlineSize значение SHADER_PARAMETER_POINTER_ALIGNMENT
456   Иначе
456     Если (StructElement.Type->StructElements.Num() > 0)
460       Записывает в InlineSize значение MemberTotalSizes[Index]
462     Иначе
464       Записывает в InlineSize значение StructElement.Type->GetResourceElementSize()
468   Обновляет PadOffsets[Index] операцией += с InlineSize
470   Объявляет — int32 Pad = MemberTotalSizes[Index] - InlineSize;
471   Вызывает Pads.Add(Pad)
474 Объявляет — TArray<FString> Elements;
475 Вызывает Elements.Reserve(StructElements.Num())
476 Цикл — for (int32 Index = 0; Index < StructElements.Num(); Index++)
478   Объявляет — const FStructElement& StructElement = StructElements[Index];
480   Объявляет — FName MemberTypeNameToUse = StructElement.Type->Name;
481   Если (const FName* Replacement = InTypeNamesToReplace.Find(StructElement.Type->Name))
483     Записывает в MemberTypeNameToUse значение *Replacement
486   Вызывает Elements.Add(FString::Printf(TEXT("    %s %s;\n"), *StructElement.Type.ValueTypePtr->ToString(MemberTypeNameToUse), *StructElement.Name.ToString()))
489   Если (Pads[Index] > 0)
491     Если (ensure(Pads[Index] % 4 == 0))
493       Объявляет — const int32 NumPads = Pads[Index] / 4;
495       Объявляет — const FString CommentPrefix = bCommentPaddings ? TEXT("// ") : TEXT("");
497       Если (NumPads == 1)
499         Вызывает Elements.Add(FString::Printf(TEXT("    %sfloat Padding_%s_%d;\n"), *CommentPrefix, *StructElement.Name.ToString(), PadOffsets[Index]))
501       Иначе
503         Вызывает Elements.Add(FString::Printf(TEXT("    %sfloat Padding_%s_%d[%d];\n"), *CommentPrefix, *StructElement.Name.ToString(), PadOffsets[Index], NumPads))
509 Объявляет — FName TypeNameToUse = Name;
510 Если (const FName* Replacement = InTypeNamesToReplace.Find(Name))
512   Записывает в TypeNameToUse значение *Replacement
515 Возвращает FString::Printf(TEXT("struct %s {\n%s}"), *TypeNameToUse.ToString(), *FString::Join(Elements, TEXT("")))
```

<a id="sym-601676"></a>

## FShaderValueType::GetMemberStructTypes

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 520 · function

```
TArray<FShaderValueTypeHandle> FShaderValueType::GetMemberStructTypes() const
```

AST · строки 520–550

```
522 Операция — struct FStructCollector { void WalkMembers(const FShaderValueType& InType, TArray<FShaderValueTypeHandle>& OutResults) { for (const FStructElement& StructElement : InType.StructElements) { if (StructElement.Type->Type == EShaderFundamentalType::Struct) { if (!StructsSeen.Contains(StructElement.Type->Name)) { WalkMembers(*StructElement.Type, OutResults); OutResults.Add(StructElement.Type); StructsSeen.Add(StructElement.Type->Name); } } } }; TSet<FName> StructsSeen; }
543 Объявляет — TArray<FShaderValueTypeHandle> Results;
544 Вызывает Results.Reserve(4)
546 Объявляет — FStructCollector Collector;
547 Вызывает Collector.WalkMembers(*this, Results)
549 Возвращает Results
```

<a id="sym-601677"></a>

## FShaderValueType::GetMemberStructTypes::FStructCollector::WalkMembers

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 524 · function

```
void FShaderValueType::GetMemberStructTypes::FStructCollector::WalkMembers(const FShaderValueType & InType,TArray<FShaderValueTypeHandle> & OutResults)
```

AST · строки 524–538

```
526 Перебор — for (const FStructElement& StructElement : InType.StructElements)
528   Если (StructElement.Type->Type == EShaderFundamentalType::Struct)
530     Если (!StructsSeen.Contains(StructElement.Type->Name))
532       Вызывает WalkMembers(*StructElement.Type, OutResults)
533       Вызывает OutResults.Add(StructElement.Type)
534       Вызывает StructsSeen.Add(StructElement.Type->Name)
```

<a id="sym-601678"></a>

## FShaderValueType::GetResourceElementSize

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 553 · function

```
int32 FShaderValueType::GetResourceElementSize() const
```

AST · строки 553–586

```
555 Объявляет — int32 Size = 0;
557 Выбор ветви — switch (Type)
559   Ветка EShaderFundamentalType::Bool
560   Ветка EShaderFundamentalType::Int
561   Ветка EShaderFundamentalType::Uint
562   Ветка EShaderFundamentalType::Float
563     Записывает в Size значение 4
564     Выходит из ближайшего цикла или switch — break;
565   Ветка EShaderFundamentalType::Struct
566     Перебор — for (const FStructElement& Elem: StructElements)
568       Обновляет Size операцией += с Elem.Type->GetResourceElementSize()
570     Выходит из ближайшего цикла или switch — break;
573 Выбор ветви — switch(DimensionType)
575   Ветка EShaderFundamentalDimensionType::Scalar
576     Выходит из ближайшего цикла или switch — break;
577   Ветка EShaderFundamentalDimensionType::Vector
578     Обновляет Size операцией *= с VectorElemCount
579     Выходит из ближайшего цикла или switch — break;
580   Ветка EShaderFundamentalDimensionType::Matrix
581     Обновляет Size операцией *= с MatrixRowCount * MatrixColumnCount
582     Выходит из ближайшего цикла или switch — break;
585 Возвращает Size
```

<a id="sym-601679"></a>

## FShaderValueType::GetZeroValueAsString

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 589 · function

```
FString FShaderValueType::GetZeroValueAsString() const
```

AST · строки 589–632

```
591 Объявляет — FString FundamentalZeroConstant;
592 Выбор ветви — switch(Type)
594   Ветка EShaderFundamentalType::None
595     Вызывает checkNoEntry()
596     Выходит из ближайшего цикла или switch — break;
597   Ветка EShaderFundamentalType::Bool
598     Записывает в FundamentalZeroConstant значение TEXT("false")
599     Выходит из ближайшего цикла или switch — break;
600   Ветка EShaderFundamentalType::Int
601   Ветка EShaderFundamentalType::Uint
602     Записывает в FundamentalZeroConstant значение TEXT("0")
603     Выходит из ближайшего цикла или switch — break;
604   Ветка EShaderFundamentalType::Float
605     Записывает в FundamentalZeroConstant значение TEXT("0.0f")
606     Выходит из ближайшего цикла или switch — break;
607   Ветка EShaderFundamentalType::Struct
608     Вызывает checkf(Type != EShaderFundamentalType::Struct, TEXT("Structs not supported yet."))
609     Выходит из ближайшего цикла или switch — break;
612 Объявляет — int32 ValueCount = 0;
613 Выбор ветви — switch(DimensionType)
615   Ветка EShaderFundamentalDimensionType::Scalar
616     Записывает в ValueCount значение 1
617     Выходит из ближайшего цикла или switch — break;
619   Ветка EShaderFundamentalDimensionType::Vector
620     Записывает в ValueCount значение VectorElemCount
621     Выходит из ближайшего цикла или switch — break;
623   Ветка EShaderFundamentalDimensionType::Matrix
624     Записывает в ValueCount значение MatrixRowCount * MatrixColumnCount
625     Выходит из ближайшего цикла или switch — break;
628 Объявляет — TArray<FString> ValueArray;
629 Вызывает ValueArray.Init(FundamentalZeroConstant, ValueCount)
631 Возвращает FString::Printf(TEXT("%s(%s)"), *ToString(), *FString::Join(ValueArray, TEXT(", ")))
```

<a id="sym-601680"></a>

## operator <<

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 635 · function

```
FArchive & operator <<(FArchive & InArchive,FShaderValueTypeHandle & InHandle)
```

Границы Ctags · строки 635–690

```
637 Объявляет — FShaderValueType ValueTypeTemp;
638 Объявляет — FShaderValueType *ValueTypePtr;
640 Вызывает InArchive.UsingCustomVersion(FComputeFrameworkObjectVersion::GUID)
642 Если (InArchive.IsLoading())
644   Записывает в ValueTypePtr значение &ValueTypeTemp
646 Иначе
646   Если (InHandle.ValueTypePtr)
648     Записывает в ValueTypePtr значение const_cast<FShaderValueType*>(InHandle.ValueTypePtr)
650   Иначе
652     Записывает в ValueTypeTemp.Type значение EShaderFundamentalType::None
653     Записывает в ValueTypePtr значение &ValueTypeTemp
656 Операция — InArchive << ValueTypePtr->Type
659 Если (InArchive.CustomVer(FComputeFrameworkObjectVersion::GUID) >= FComputeFrameworkObjectVersion::InitialVersion)
661   Операция — InArchive << ValueTypePtr->bIsDynamicArray
664 Если (ValueTypePtr->Type == EShaderFundamentalType::Struct)
666   Операция — InArchive << ValueTypePtr->Name
667   Операция — InArchive << ValueTypePtr->StructElements
669 Иначе
671   Операция — InArchive << ValueTypePtr->DimensionType
673   Если (ValueTypePtr->DimensionType == EShaderFundamentalDimensionType::Vector)
675     Операция — InArchive << ValueTypePtr->VectorElemCount
677   Иначе
677     Если (ValueTypePtr->DimensionType == EShaderFundamentalDimensionType::Matrix)
679       Операция — InArchive << ValueTypePtr->MatrixRowCount
680       Операция — InArchive << ValueTypePtr->MatrixColumnCount
684 Если (InArchive.IsLoading())
686   Записывает в InHandle значение FShaderValueType::GetOrCreate(MoveTemp(ValueTypeTemp))
689 Возвращает InArchive
```

<a id="sym-601681"></a>

## operator <<

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 692 · function

```
FArchive & operator <<(FArchive & InArchive,FShaderValueType::FStructElement & InElement)
```

Границы Ctags · строки 692–697

```
694 Операция — InArchive << InElement.Name
695 Операция — InArchive << InElement.Type
696 Возвращает InArchive
```

<a id="sym-601682"></a>

## FShaderParamTypeDefinition::ParseResource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 712 · function

```
EShaderResourceType FShaderParamTypeDefinition::ParseResource(const FString & Str)
```

AST · строки 712–723

```
714 Перебор — for (auto& Pair : ResTypeStringMap)
716   Если (Str.Contains(Pair.Value))
718     Возвращает Pair.Key
722 Возвращает EShaderResourceType::None
```

<a id="sym-601683"></a>

## FShaderParamTypeDefinition::ResetTypeDeclaration

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 725 · function

```
void FShaderParamTypeDefinition::ResetTypeDeclaration()
```

AST · строки 725–756

```
728 Объявляет — FString TypeDecl;
729 Если (BindingType == EShaderParamBindingType::ReadWriteResource)
731   Вызывает TypeDecl.Append(TEXT("RW"))
734 Объявляет — const bool bIsResourceType = BindingType == EShaderParamBindingType::ReadOnlyResource || BindingType == EShaderParamBindingType::ReadWriteResource;
735 Если (bIsResourceType)
737   Объявляет — auto* foundItem = Algo::FindByPredicate( ResTypeStringMap, [this](const FResourceStingPair& Pair) { return Pair.Key == ResourceType; });
743   Вызывает check(foundItem)
745   Вызывает TypeDecl.Appendf(TEXT("%s<"), *foundItem->Value)
748 Вызывает TypeDecl.Append(ValueType->ToString())
750 Если (bIsResourceType)
752   Вызывает TypeDecl.AppendChar(TEXT('>'))
755 Записывает в TypeDeclaration значение MoveTemp(TypeDecl)
```

<a id="sym-601684"></a>

## FShaderParamTypeDefinition::ResetTypeDeclaration::__anon2340628b0102

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 740 · function

```
FShaderParamTypeDefinition::ResetTypeDeclaration::__anon2340628b0102(const FResourceStingPair& Pair)
```

Лямбда AST · строки 740–742

```
739 Захват лямбды — [this]
741 Возвращает Pair.Key == ResourceType
```

<a id="sym-601685"></a>

## FShaderFunctionDefinition::SetName

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 759 · function

```
FShaderFunctionDefinition & FShaderFunctionDefinition::SetName(FString InName)
```

Границы Ctags · строки 759–763

```
761 Записывает в Name значение InName
762 Возвращает *this
```

<a id="sym-601686"></a>

## FShaderFunctionDefinition::AddParam

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 765 · function

```
FShaderFunctionDefinition & FShaderFunctionDefinition::AddParam(FShaderValueTypeHandle InValueType,EShaderParamModifier InModifier)
```

Границы Ctags · строки 765–773

```
767 Объявляет — FShaderParamTypeDefinition Def;
768 Записывает в Def.ValueType значение InValueType
769 Записывает в Def.Modifier значение InModifier
770 Вызывает Def.ResetTypeDeclaration()
771 Вызывает ParamTypes.Add(Def)
772 Возвращает *this
```

<a id="sym-601687"></a>

## FShaderFunctionDefinition::AddParam

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 775 · function

```
FShaderFunctionDefinition & FShaderFunctionDefinition::AddParam(EShaderFundamentalType InType,int32 InRowCount,int32 InColumnCount,EShaderParamModifier InModifier)
```

Границы Ctags · строки 775–797

```
777 Объявляет — FShaderParamTypeDefinition Def;
778 Записывает в Def.Modifier значение InModifier
780 Если (InRowCount > 0 && InColumnCount > 0)
782   Записывает в Def.ValueType значение FShaderValueType::Get(InType, InRowCount, InColumnCount)
784 Иначе
784   Если (InRowCount > 0)
786     Записывает в Def.ValueType значение FShaderValueType::Get(InType, InRowCount)
788   Иначе
790     Записывает в Def.ValueType значение FShaderValueType::Get(InType)
793 Вызывает Def.ResetTypeDeclaration()
795 Вызывает ParamTypes.Add(Def)
796 Возвращает *this
```

<a id="sym-601688"></a>

## FShaderFunctionDefinition::AddReturnType

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 799 · function

```
FShaderFunctionDefinition & FShaderFunctionDefinition::AddReturnType(FShaderValueTypeHandle InValueType)
```

Границы Ctags · строки 799–814

```
802 Вызывает ensure(!bHasReturnType)
803 Записывает в bHasReturnType значение true
806 Вызывает AddParam(InValueType)
809 Цикл — for (int I = ParamTypes.Num() - 1; I > 0; --I)
811   Вызывает ParamTypes.Swap(I, I - 1)
813 Возвращает *this
```

<a id="sym-601689"></a>

## FShaderFunctionDefinition::AddReturnType

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParamTypeDefinition.cpp, строка 816 · function

```
FShaderFunctionDefinition & FShaderFunctionDefinition::AddReturnType(EShaderFundamentalType InType,int32 InRowCount,int32 InColumnCount)
```

Границы Ctags · строки 816–831

```
819 Вызывает ensure(!bHasReturnType)
820 Записывает в bHasReturnType значение true
823 Вызывает AddParam(InType, InRowCount, InColumnCount)
826 Цикл — for (int I = ParamTypes.Num() - 1; I > 0; --I)
828   Вызывает ParamTypes.Swap(I, I - 1)
830 Возвращает *this
```

<a id="sym-601690"></a>

## FShaderParametersMetadataAllocations::~FShaderParametersMetadataAllocations

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Private/ShaderParameterMetadataAllocation.cpp, строка 6 · function

```
FShaderParametersMetadataAllocations::~FShaderParametersMetadataAllocations()
```

AST · строки 6–12

```
8 Перебор — for (FShaderParametersMetadata* ShaderParameterMetadata : ShaderParameterMetadatas)
10   Операция — delete ShaderParameterMetadata
```

<a id="sym-601691"></a>

## UComputeDataInterface::GetClassName

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 29 · function

```
TCHAR const * UComputeDataInterface::GetClassName() const
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 29–31

```
31 Возвращает false
```

<a id="sym-601692"></a>

## UComputeDataInterface::CanSupportUnifiedDispatch

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 33 · function

```
bool UComputeDataInterface::CanSupportUnifiedDispatch() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-601693"></a>

## UComputeDataInterface::GetDefines

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 35 · function

```
void UComputeDataInterface::GetDefines(FComputeKernelDefinitionSet & OutDefinitionSet) const
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-601694"></a>

## UComputeDataInterface::GetPermutations

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 37 · function

```
void UComputeDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-601695"></a>

## UComputeDataInterface::GetSupportedInputs

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 39 · function

```
void UComputeDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-601696"></a>

## UComputeDataInterface::GetSupportedOutputs

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 41 · function

```
void UComputeDataInterface::GetSupportedOutputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-601697"></a>

## UComputeDataInterface::GetShaderParameters

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 43 · function

```
void UComputeDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-601698"></a>

## UComputeDataInterface::GetShaderVirtualPath

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 45 · function

```
TCHAR const * UComputeDataInterface::GetShaderVirtualPath() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 45–45

```
45 Возвращает nullptr
```

<a id="sym-601699"></a>

## UComputeDataInterface::GetShaderHash

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 47 · function

```
void UComputeDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-601700"></a>

## UComputeDataInterface::GetStructDeclarations

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 49 · function

```
void UComputeDataInterface::GetStructDeclarations(TSet<FString> & OutStructsSeen,TArray<FString> & OutStructs) const
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-601701"></a>

## UComputeDataInterface::GetHLSL

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 51 · function

```
void UComputeDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-601702"></a>

## UComputeDataInterface::GetRequiresReadback

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 53 · function

```
bool UComputeDataInterface::GetRequiresReadback() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-601703"></a>

## UComputeDataInterface::GetRequiresPreSubmitCall

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 55 · function

```
bool UComputeDataInterface::GetRequiresPreSubmitCall() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-601704"></a>

## UComputeDataInterface::GetRequiresPostSubmitCall

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 57 · function

```
bool UComputeDataInterface::GetRequiresPostSubmitCall() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-601705"></a>

## UComputeDataInterface::GetRequiresPerKernelInputOutputMasks

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 59 · function

```
bool UComputeDataInterface::GetRequiresPerKernelInputOutputMasks() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-601706"></a>

## UComputeDataInterface::GetBindingType

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 61 · function

```
UClass * UComputeDataInterface::GetBindingType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 61–61

```
61 Возвращает nullptr
```

<a id="sym-601707"></a>

## UComputeDataInterface::CreateDataProvider

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 63 · function

```
UComputeDataProvider * UComputeDataInterface::CreateDataProvider() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 63–63

```
63 Возвращает nullptr
```

<a id="sym-601708"></a>

## UComputeDataInterface::CreateDataProvider

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataInterface.h, строка 66 · function

```
UComputeDataProvider * UComputeDataInterface::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 66–66

```
66 Возвращает nullptr
```

<a id="sym-601709"></a>

## UComputeDataProvider::Initialize

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 29 · function

```
void UComputeDataProvider::Initialize(UComputeDataInterface const * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-601710"></a>

## UComputeDataProvider::Initialize

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 30 · function

```
void UComputeDataProvider::Initialize(int32 InDataInterfaceIndex,UComputeDataInterface const * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

Передаёт управление Initialize с аргументами InDataInterface, InBinding, InInputMask, InOutputMask. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
```

<a id="sym-601711"></a>

## UComputeDataProvider::InitializePerKernelInputOutputMasks

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 47 · function

```
void UComputeDataProvider::InitializePerKernelInputOutputMasks(TMap<int32,FInputOutputMask> && InPerKernelMasks)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-601712"></a>

## UComputeDataProvider::GetRenderProxy

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 53 · function

```
FComputeDataProviderRenderProxy * UComputeDataProvider::GetRenderProxy()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 53–53

```
53 Возвращает nullptr
```

<a id="sym-601713"></a>

## UComputeDataProvider::Reset

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 56 · function

```
void UComputeDataProvider::Reset()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-601714"></a>

## FComputeDataProviderRenderProxy::~FComputeDataProviderRenderProxy

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 66 · prototype

```
FComputeDataProviderRenderProxy::~FComputeDataProviderRenderProxy()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-601715"></a>

## FComputeDataProviderRenderProxy::GetDispatchThreadCount

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 72 · function

```
int32 FComputeDataProviderRenderProxy::GetDispatchThreadCount(TArray<FIntVector> & ThreadCounts) const
```

AST · строки 72–72

```
72 Возвращает 0
```

<a id="sym-601716"></a>

## FComputeDataProviderRenderProxy::IsValid

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 85 · function

```
bool FComputeDataProviderRenderProxy::IsValid(FValidationData const & InValidationData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-601717"></a>

## FComputeDataProviderRenderProxy::GatherPermutations

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 99 · function

```
void FComputeDataProviderRenderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-601718"></a>

## FComputeDataProviderRenderProxy::AllocateResources

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 110 · function

```
void FComputeDataProviderRenderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-601719"></a>

## FComputeDataProviderRenderProxy::GatherDispatchData

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 125 · function

```
void FComputeDataProviderRenderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-601720"></a>

## FComputeDataProviderRenderProxy::GetReadbackData

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 141 · function

```
void FComputeDataProviderRenderProxy::GetReadbackData(TArray<FReadbackData> & OutReadbackData) const
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-601721"></a>

## FComputeDataProviderRenderProxy::PreSubmit

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 144 · function

```
void FComputeDataProviderRenderProxy::PreSubmit(FComputeContext & Context) const
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-601722"></a>

## FComputeDataProviderRenderProxy::PostSubmit

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 147 · function

```
void FComputeDataProviderRenderProxy::PostSubmit(FComputeContext & Context) const
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-601723"></a>

## FComputeDataProviderRenderProxy::MakeStridedParameterView

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 152 · function

```
TStridedView<ElementType> FComputeDataProviderRenderProxy::MakeStridedParameterView(FDispatchData const & InDispatchData)
```

AST · строки 152–155

```
154 Возвращает TStridedView<ElementType>(InDispatchData.ParameterBufferStride, (ElementType*)(InDispatchData.ParameterBuffer + InDispatchData.ParameterBufferOffset), InDispatchData.NumInvocations)
```

<a id="sym-601724"></a>

## FComputeDataProviderRenderProxy::PostGraphDispatch

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 159 · function

```
void FComputeDataProviderRenderProxy::PostGraphDispatch(FRDGBuilder & GraphBuilder) const
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-601725"></a>

## FComputeDataProviderRenderProxy::PreSubmit

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 161 · prototype

```
void FComputeDataProviderRenderProxy::PreSubmit(FRDGBuilder & InGraphBuilder) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601342)

<a id="sym-601726"></a>

## FComputeDataProviderRenderProxy::PostSubmit

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeDataProvider.h, строка 163 · prototype

```
void FComputeDataProviderRenderProxy::PostSubmit(FRDGBuilder & InGraphBuilder) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601343)

<a id="sym-601727"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeFramework.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogComputeFramework,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-601728"></a>

## ComputeFramework::IsSupported

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeFramework.h, строка 15 · prototype

```
bool ComputeFramework::IsSupported(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-0602.md#sym-601345)

Комментарий исходника

```
Returns true if ComputeFramework is supported on a platform.
```

<a id="sym-601729"></a>

## ComputeFramework::IsEnabled

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeFramework.h, строка 18 · prototype

```
bool ComputeFramework::IsEnabled()
```

[Разбор связанной реализации](symbols-0602.md#sym-601346)

Комментарий исходника

```
Returns true if ComputeFramework is currently enabled.
```

<a id="sym-601730"></a>

## ComputeFramework::IsDeferredCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeFramework.h, строка 21 · prototype

```
bool ComputeFramework::IsDeferredCompilation()
```

[Разбор связанной реализации](symbols-0602.md#sym-601347)

Комментарий исходника

```
Returns true if compute graphs are compiled on first use instead of on PostLoad().
```

<a id="sym-601731"></a>

## ComputeFramework::RebuildComputeGraphs

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeFramework.h, строка 24 · prototype

```
void ComputeFramework::RebuildComputeGraphs()
```

[Разбор связанной реализации](symbols-0602.md#sym-601348)

Комментарий исходника

```
Rebuild all compute graphs.
```

<a id="sym-601732"></a>

## ComputeFramework::TickCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeFramework.h, строка 27 · prototype

```
void ComputeFramework::TickCompilation(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0602.md#sym-601349)

Комментарий исходника

```
Tick shader compilation.
```

<a id="sym-601733"></a>

## ComputeFramework::FlushWork

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeFramework.h, строка 30 · prototype

```
void ComputeFramework::FlushWork(FSceneInterface const * InScene,FName InExecutionGroupName)
```

[Разбор связанной реализации](symbols-0602.md#sym-601350)

Комментарий исходника

```
Flush any enqueued ComputeGraph work for a given execution group.
```

<a id="sym-601734"></a>

## ComputeFramework::AbortWork

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeFramework.h, строка 33 · prototype

```
void ComputeFramework::AbortWork(FSceneInterface const * InScene,UObject * OwnerPointer)
```

[Разбор связанной реализации](symbols-0602.md#sym-601352)

Комментарий исходника

```
Aborts any queued work associated with the scene / execution group / owner pointer tuple.
```

<a id="sym-601735"></a>

## FComputeFrameworkObjectVersion::FComputeFrameworkObjectVersion

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeFrameworkObjectVersion.h, строка 11 · prototype

```
FComputeFrameworkObjectVersion::FComputeFrameworkObjectVersion()
```

Явное объявление · строки 11–11

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-601736"></a>

## FComputeGraphEdge::FComputeGraphEdge

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 56 · function

```
FComputeGraphEdge::FComputeGraphEdge()
```

AST · строки 56–62

```
57 Инициализирует — : KernelIndex(0) , KernelBindingIndex(0) , DataInterfaceIndex(0) , DataInterfaceBindingIndex(0) , bKernelInput(false)
62 Пустое тело функции.
```

<a id="sym-601737"></a>

## UComputeGraph::UComputeGraph

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 100 · prototype

```
UComputeGraph::UComputeGraph()
```

[Разбор связанной реализации](symbols-0602.md#sym-601490)

<a id="sym-601738"></a>

## UComputeGraph::UComputeGraph

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 101 · prototype

```
UComputeGraph::UComputeGraph(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0602.md#sym-601491)

<a id="sym-601739"></a>

## UComputeGraph::UComputeGraph

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 102 · prototype

```
UComputeGraph::UComputeGraph(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0602.md#sym-601492)

<a id="sym-601740"></a>

## UComputeGraph::OnKernelCompilationComplete

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 105 · function

```
void UComputeGraph::OnKernelCompilationComplete(int32 InKernelIndex,FComputeKernelCompileResults const & InCompileResults)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-601741"></a>

## UComputeGraph::ValidateGraph

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 111 · prototype

```
bool UComputeGraph::ValidateGraph(FString * OutErrors=nullptr)
```

[Разбор связанной реализации](symbols-0602.md#sym-601499)

Комментарий исходника

```
Returns true if graph is valid. 
A valid graph should be guaranteed to compile, assuming the underlying shader code is well formed.
```

<a id="sym-601742"></a>

## UComputeGraph::GetNumBindingObjects

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 114 · function

```
int32 UComputeGraph::GetNumBindingObjects() const
```

Возвращает результат Bindings.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает Bindings.Num()
```

<a id="sym-601743"></a>

## UComputeGraph::CreateDataProviders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 121 · prototype

```
void UComputeGraph::CreateDataProviders(int32 InBindingIndex,TObjectPtr<UObject> & InBindingObject,TArray<TObjectPtr<UComputeDataProvider>> & InOutDataProviders) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601503)

Комментарий исходника

```
Create UComputeDataProvider objects to match the current UComputeDataInterface objects and initialize them. 
We attempt to setup bindings from the InBindingObjects.
The caller is responsible for any data provider binding not handled by the default behavior.
```

<a id="sym-601744"></a>

## UComputeGraph::InitializeDataProviders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 124 · prototype

```
void UComputeGraph::InitializeDataProviders(int32 InBindingIndex,TObjectPtr<UObject> & InBindingObject,TArray<TObjectPtr<UComputeDataProvider>> & InDataProviders) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601504)

Комментарий исходника

```
Initialize the data providers.
```

<a id="sym-601745"></a>

## UComputeGraph::ValidateProviders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 127 · prototype

```
bool UComputeGraph::ValidateProviders(TArray<TObjectPtr<UComputeDataProvider>> const & DataProviders) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601501)

Комментарий исходника

```
Returns true if there is a valid DataProvider entry for each of our DataInterfaces.
```

<a id="sym-601746"></a>

## UComputeGraph::GetRenderProxy

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 130 · prototype

```
FComputeGraphRenderProxy const * UComputeGraph::GetRenderProxy() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601507)

Комментарий исходника

```
Get the render proxy which is a copy of all data required by the render thread.
```

<a id="sym-601747"></a>

## UComputeGraph::UpdateResources

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 136 · prototype

```
void UComputeGraph::UpdateResources(bool bSync=false)
```

[Разбор связанной реализации](symbols-0602.md#sym-601505)

Комментарий исходника

```
Call after changing the graph to build the graph resources for rendering.
This will trigger any required shader compilation. By default it does async compilation
```

<a id="sym-601748"></a>

## UComputeGraph::HasKernelResourcesPendingShaderCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 142 · prototype

```
bool UComputeGraph::HasKernelResourcesPendingShaderCompilation() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601506)

Комментарий исходника

```
Shader compilations triggered by UpdateResources() are async,
This checks if all kernel resources are ready.
```

<a id="sym-601749"></a>

## UComputeGraph::Serialize

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 146 · prototype

```
void UComputeGraph::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0602.md#sym-601494)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-601750"></a>

## UComputeGraph::PostLoad

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 147 · prototype

```
void UComputeGraph::PostLoad()
```

[Разбор связанной реализации](symbols-0602.md#sym-601495)

<a id="sym-601751"></a>

## UComputeGraph::BeginDestroy

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 148 · prototype

```
void UComputeGraph::BeginDestroy()
```

[Разбор связанной реализации](symbols-0602.md#sym-601493)

<a id="sym-601752"></a>

## UComputeGraph::OnCookEvent

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 150 · prototype

```
void UComputeGraph::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

[Разбор связанной реализации](symbols-0602.md#sym-601498)

<a id="sym-601753"></a>

## UComputeGraph::BeginCacheForCookedPlatformData

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 151 · prototype

```
void UComputeGraph::BeginCacheForCookedPlatformData(ITargetPlatform const * TargetPlatform)
```

[Разбор связанной реализации](symbols-0602.md#sym-601523)

<a id="sym-601754"></a>

## UComputeGraph::IsCachedCookedPlatformDataLoaded

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 152 · prototype

```
bool UComputeGraph::IsCachedCookedPlatformDataLoaded(ITargetPlatform const * TargetPlatform)
```

[Разбор связанной реализации](symbols-0602.md#sym-601524)

<a id="sym-601755"></a>

## UComputeGraph::ClearCachedCookedPlatformData

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 153 · prototype

```
void UComputeGraph::ClearCachedCookedPlatformData(ITargetPlatform const * TargetPlatform)
```

[Разбор связанной реализации](symbols-0602.md#sym-601525)

<a id="sym-601756"></a>

## UComputeGraph::ClearAllCachedCookedPlatformData

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 154 · prototype

```
void UComputeGraph::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-0602.md#sym-601526)

<a id="sym-601757"></a>

## UComputeGraph::BuildKernelShaderMetadata

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 160 · prototype

```
FShaderParametersMetadata * UComputeGraph::BuildKernelShaderMetadata(int32 InKernelIndex,FShaderParametersMetadataAllocations & InOutAllocations) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601509)

Комментарий исходника

```
Build the shader metadata which describes bindings for a kernel with its linked data interfaces.
```

<a id="sym-601758"></a>

## UComputeGraph::BuildShaderPermutationVectors

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 162 · prototype

```
void UComputeGraph::BuildShaderPermutationVectors(TArray<FComputeKernelPermutationVector> & OutShaderPermutationVectors) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601510)

Комментарий исходника

```
Build the shader permutation vectors for all kernels in the graph.
```

<a id="sym-601759"></a>

## UComputeGraph::CreateRenderProxy

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 164 · prototype

```
FComputeGraphRenderProxy * UComputeGraph::CreateRenderProxy() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601511)

Комментарий исходника

```
Create the render proxy.
```

<a id="sym-601760"></a>

## UComputeGraph::ReleaseRenderProxy

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 166 · prototype

```
void UComputeGraph::ReleaseRenderProxy(FComputeGraphRenderProxy * InProxy) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601512)

Комментарий исходника

```
Release the render proxy.
```

<a id="sym-601761"></a>

## UComputeGraph::GetDataInterfaceInputOutputMasks

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 168 · prototype

```
void UComputeGraph::GetDataInterfaceInputOutputMasks(int32 InDataInterfaceIndex,uint64 & OutInputMask,uint64 & OutOutputMask) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601514)

Комментарий исходника

```
Returns input and output masks for the given data interface.
```

<a id="sym-601762"></a>

## UComputeGraph::BuildKernelSource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 172 · prototype

```
FString UComputeGraph::BuildKernelSource(int32 KernelIndex,UComputeKernelSource const & InKernelSource,TMap<FString,FString> const & InAdditionalSources,FString & OutHashKey,TMap<FString,FString> & OutGeneratedSources,FComputeKernelDefinitionSet & OutDefinitionSet,FComputeKernelPermutationVector & OutPermutationVector) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601518)

Комментарий исходника

```
Build the HLSL source for a kernel with its linked data interfaces.
```

<a id="sym-601763"></a>

## UComputeGraph::CacheResourceShadersForRendering

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 182 · prototype

```
void UComputeGraph::CacheResourceShadersForRendering(uint32 CompilationFlags)
```

[Разбор связанной реализации](symbols-0602.md#sym-601520)

Комментарий исходника

```
Cache shader resources for all kernels in the graph.
```

<a id="sym-601764"></a>

## UComputeGraph::CacheCookedResourceShadersForRendering

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 185 · prototype

```
bool UComputeGraph::CacheCookedResourceShadersForRendering()
```

[Разбор связанной реализации](symbols-0602.md#sym-601519)

Комментарий исходника

```
For cooked packages, promote inline shader maps to the render thread. Returns false if any kernel was missing an inline shader map.
```

<a id="sym-601765"></a>

## UComputeGraph::CacheShadersForResource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 188 · prototype

```
void UComputeGraph::CacheShadersForResource(EShaderPlatform ShaderPlatform,ITargetPlatform const * TargetPlatform,uint32 CompilationFlags,FComputeKernelResource * Kernel)
```

Комментарий исходника

```
Cache shader resources for a specific compute kernel. This will trigger any required shader compilation.
```

<a id="sym-601766"></a>

## UComputeGraph::ShaderCompileCompletionCallback

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 195 · prototype

```
void UComputeGraph::ShaderCompileCompletionCallback(FComputeKernelResource const * KernelResource)
```

[Разбор связанной реализации](symbols-0602.md#sym-601522)

Комментарий исходника

```
Callback to handle result of kernel shader compilations.
```

<a id="sym-601767"></a>

## UComputeGraph::FComputeKernelResourceSet::Reset

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 222 · prototype

```
void UComputeGraph::FComputeKernelResourceSet::Reset()
```

[Разбор связанной реализации](symbols-0602.md#sym-601527)

Комментарий исходника

```
Release all resources.
```

<a id="sym-601768"></a>

## UComputeGraph::FComputeKernelResourceSet::Get

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 224 · prototype

```
FComputeKernelResource const * UComputeGraph::FComputeKernelResourceSet::Get() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601528)

Комментарий исходника

```
Get the appropriate kernel resource for rendering.
```

<a id="sym-601769"></a>

## UComputeGraph::FComputeKernelResourceSet::GetOrCreate

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 226 · prototype

```
FComputeKernelResource * UComputeGraph::FComputeKernelResourceSet::GetOrCreate()
```

[Разбор связанной реализации](symbols-0602.md#sym-601529)

Комментарий исходника

```
Get the appropriate kernel resource for rendering. Create a new empty resource if one doesn't exist.
```

<a id="sym-601770"></a>

## UComputeGraph::FComputeKernelResourceSet::Serialize

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 228 · prototype

```
void UComputeGraph::FComputeKernelResourceSet::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0602.md#sym-601530)

Комментарий исходника

```
Serialize the resources including the shader maps.
```

<a id="sym-601771"></a>

## UComputeGraph::FComputeKernelResourceSet::ProcessSerializedShaderMaps

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 230 · prototype

```
void UComputeGraph::FComputeKernelResourceSet::ProcessSerializedShaderMaps()
```

[Разбор связанной реализации](symbols-0602.md#sym-601531)

Комментарий исходника

```
Apply shader maps found in Serialize(). Call this from PostLoad().
```

<a id="sym-601772"></a>

## UComputeGraph::FComputeKernelResourceSet::CacheInlineShaders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 232 · prototype

```
bool UComputeGraph::FComputeKernelResourceSet::CacheInlineShaders()
```

[Разбор связанной реализации](symbols-0602.md#sym-601532)

Комментарий исходника

```
Cache inline shader map for rendering. Returns false if no inline shader map was available.
```

<a id="sym-601773"></a>

## UComputeGraph::FComputeKernelResourceSet::CancelCompilation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraph.h, строка 235 · prototype

```
void UComputeGraph::FComputeKernelResourceSet::CancelCompilation()
```

[Разбор связанной реализации](symbols-0602.md#sym-601533)

<a id="sym-601774"></a>

## FComputeGraphBuilder::FComputeGraphBuilder

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphBuilder.h, строка 35 · prototype

```
FComputeGraphBuilder::FComputeGraphBuilder()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-601775"></a>

## FComputeGraphBuilder::FComputeGraphBuilder

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphBuilder.h, строка 36 · prototype

```
FComputeGraphBuilder::FComputeGraphBuilder(const FComputeGraphBuilder &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-601776"></a>

## FComputeGraphBuilder::operator =

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphBuilder.h, строка 37 · prototype

```
FComputeGraphBuilder & FComputeGraphBuilder::operator =(const FComputeGraphBuilder &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-601777"></a>

## FComputeGraphBuilder::AddKernel

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphBuilder.h, строка 43 · prototype

```
UE_API FKernelHandle FComputeGraphBuilder::AddKernel(UComputeKernelSource * Source,FName Name=NAME_None)
```

[Разбор связанной реализации](symbols-0602.md#sym-601534)

Комментарий исходника

```
Add a kernel. Source must outlive the builder (typically owned by a UObject outer). 
Source will be modified by Build() which resets it's inputs and outputs to the new ones applied by the builder.
```

<a id="sym-601778"></a>

## FComputeGraphBuilder::AddDataInterface

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphBuilder.h, строка 46 · prototype

```
UE_API FInterfaceHandle FComputeGraphBuilder::AddDataInterface(UComputeDataInterface * Interface,UClass * BindingClass,FName Name=NAME_None)
```

[Разбор связанной реализации](symbols-0602.md#sym-601535)

Комментарий исходника

```
Add a data interface. BindingClass is the UObject subclass that will be bound at runtime.
```

<a id="sym-601779"></a>

## FComputeGraphBuilder::ConnectInput

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphBuilder.h, строка 49 · prototype

```
UE_API void FComputeGraphBuilder::ConnectInput(FKernelHandle Kernel,FStringView KernelFn,FInterfaceHandle Interface,FStringView InterfaceFn)
```

[Разбор связанной реализации](symbols-0602.md#sym-601536)

Комментарий исходника

```
Connect a kernel HLSL input parameter to a data interface read function.
```

<a id="sym-601780"></a>

## FComputeGraphBuilder::ConnectOutput

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphBuilder.h, строка 52 · prototype

```
UE_API void FComputeGraphBuilder::ConnectOutput(FKernelHandle Kernel,FStringView KernelFn,FInterfaceHandle Interface,FStringView InterfaceFn)
```

[Разбор связанной реализации](symbols-0602.md#sym-601537)

Комментарий исходника

```
Connect a kernel HLSL output parameter to a data interface write function.
```

<a id="sym-601781"></a>

## FComputeGraphBuilder::Build

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphBuilder.h, строка 58 · prototype

```
UE_API void FComputeGraphBuilder::Build(UComputeGraph & OutGraph,UObject & Outer) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601538)

Комментарий исходника

```
Apply the built topology to OutGraph, resetting any existing topology first.
Outer is used as the UObject outer for the UComputeKernel wrapper objects created internally.
```

<a id="sym-601782"></a>

## UComputeGraphComponent::UComputeGraphComponent

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphComponent.h, строка 21 · prototype

```
UE_API UComputeGraphComponent::UComputeGraphComponent()
```

[Разбор связанной реализации](symbols-0602.md#sym-601542)

<a id="sym-601783"></a>

## UComputeGraphComponent::InitializeProvider

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphComponent.h, строка 25 · prototype

```
UE_API void UComputeGraphComponent::InitializeProvider(int32 InDataInterfaceIndex,UObject * InOutDataProvider)
```

Явное объявление · строки 25–25

```
25 Событие UComputeGraphComponent::InitializeProvider допускает переопределение в Blueprint. Нативная точка реализации — InitializeProvider_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0602.md#sym-601545)

<a id="sym-601784"></a>

## UComputeGraphComponent::QueueExecute

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphComponent.h, строка 29 · prototype

```
UE_API void UComputeGraphComponent::QueueExecute()
```

[Разбор связанной реализации](symbols-0602.md#sym-601547)

Комментарий исходника

```
Queue the graph for execution at the next render update.
```

<a id="sym-601785"></a>

## UComputeGraphComponent::GetBindingObject

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphComponent.h, строка 38 · prototype

```
UObject * UComputeGraphComponent::GetBindingObject(int32 InBindingIndex)
```

Явное объявление · строки 38–38

```
38 Событие UComputeGraphComponent::GetBindingObject допускает переопределение в Blueprint. Нативная точка реализации — GetBindingObject_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0602.md#sym-601546)

<a id="sym-601786"></a>

## UComputeGraphComponent::OnRegister

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphComponent.h, строка 49 · prototype

```
void UComputeGraphComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0602.md#sym-601543)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-601787"></a>

## UComputeGraphComponent::OnUnregister

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphComponent.h, строка 50 · prototype

```
void UComputeGraphComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0602.md#sym-601544)

<a id="sym-601788"></a>

## UComputeGraphComponent::SendRenderDynamicData_Concurrent

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphComponent.h, строка 51 · prototype

```
void UComputeGraphComponent::SendRenderDynamicData_Concurrent()
```

[Разбор связанной реализации](symbols-0602.md#sym-601548)

<a id="sym-601789"></a>

## UComputeGraphComponent::DestroyRenderState_Concurrent

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphComponent.h, строка 52 · prototype

```
void UComputeGraphComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-0602.md#sym-601549)

<a id="sym-601790"></a>

## UComputeGraphComponent::ShouldCreateRenderState

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphComponent.h, строка 53 · function

```
bool UComputeGraphComponent::ShouldCreateRenderState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-601791"></a>

## FComputeGraphInstance::GENERATED_USTRUCT_BODY

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphInstance.h, строка 24 · prototype

```
FComputeGraphInstance::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-601792"></a>

## FComputeGraphInstance::SetGraphSortPriority

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphInstance.h, строка 31 · function

```
void FComputeGraphInstance::SetGraphSortPriority(uint8 InPriority)
```

Выполняет присваивание GraphSortPriority из InPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в GraphSortPriority значение InPriority
```

<a id="sym-601793"></a>

## FComputeGraphInstance::CreateDataProviders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphInstance.h, строка 37 · prototype

```
UE_API void FComputeGraphInstance::CreateDataProviders(UComputeGraph * InComputeGraph,int32 InBindingIndex,TObjectPtr<UObject> InBindingObject)
```

[Разбор связанной реализации](symbols-0602.md#sym-601550)

Комментарий исходника

```
Create and initialize the Data Provider objects for a single binding of a ComputeGraph. 
The type of binding object is expected to match the associated Binding on the UComputeGraph.
```

<a id="sym-601794"></a>

## FComputeGraphInstance::InitializeDataProviders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphInstance.h, строка 43 · prototype

```
UE_API void FComputeGraphInstance::InitializeDataProviders(UComputeGraph * InComputeGraph,int32 InBindingIndex,TObjectPtr<UObject> InBindingObject)
```

[Разбор связанной реализации](symbols-0602.md#sym-601551)

Комментарий исходника

```
Initialize the Data Provider objects for a single binding of a ComputeGraph.
The type of binding object is expected to match the associated Binding on the UComputeGraph.
```

<a id="sym-601795"></a>

## FComputeGraphInstance::ResetDataProviders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphInstance.h, строка 46 · prototype

```
UE_API void FComputeGraphInstance::ResetDataProviders()
```

[Разбор связанной реализации](symbols-0602.md#sym-601552)

Комментарий исходника

```
Clear the state within the Data Provider objects.
```

<a id="sym-601796"></a>

## FComputeGraphInstance::DestroyDataProviders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphInstance.h, строка 49 · prototype

```
UE_API void FComputeGraphInstance::DestroyDataProviders()
```

[Разбор связанной реализации](symbols-0602.md#sym-601553)

Комментарий исходника

```
Create the Data Provider objects.
```

<a id="sym-601797"></a>

## FComputeGraphInstance::GetDataProviders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphInstance.h, строка 52 · function

```
TArray<TObjectPtr<UComputeDataProvider>> & FComputeGraphInstance::GetDataProviders()
```

Границы Ctags · строки 52–52

```
52 Возвращает DataProviders
```

<a id="sym-601798"></a>

## FComputeGraphInstance::GetNumDataProviders

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphInstance.h, строка 55 · function

```
int FComputeGraphInstance::GetNumDataProviders() const
```

Возвращает результат DataProviders.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает DataProviders.Num()
```

<a id="sym-601799"></a>

## FComputeGraphInstance::EnqueueWork

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphInstance.h, строка 58 · prototype

```
UE_API bool FComputeGraphInstance::EnqueueWork(UComputeGraph * InComputeGraph,FSceneInterface const * InScene,FName InExecutionGroupName,FName InOwnerName,FSimpleDelegate InFallbackDelegate,UObject * InOwnerPointer=nullptr,uint8 InGraphSortPriorityOffset=0,TArray<TPromise<FComputeFrameworkKernelTiming>> InKernelTimingPromises={} )
```

[Разбор связанной реализации](symbols-0602.md#sym-601554)

Комментарий исходника

```
Enqueue the ComputeGraph work.
```

<a id="sym-601800"></a>

## FComputeGraphInstance::SetRenderCapturesEnabled

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeGraphInstance.h, строка 71 · function

```
void FComputeGraphInstance::SetRenderCapturesEnabled(bool bInEnable)
```

Выполняет присваивание bEnableRenderCaptures из bInEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–71

```
71 Записывает в bEnableRenderCaptures значение bInEnable
```

<a id="sym-601801"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeKernel.h, строка 35 · prototype

```
ENUM_CLASS_FLAGS(EComputeKernelFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-601802"></a>

## UComputeKernel::PostLoad

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeKernel.h, строка 58 · prototype

```
UE_API void UComputeKernel::PostLoad()
```

[Разбор связанной реализации](symbols-0602.md#sym-601568)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-601803"></a>

## FComputeKernelCompileMessage::operator ==

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeKernelCompileResult.h, строка 27 · function

```
bool FComputeKernelCompileMessage::operator ==(FComputeKernelCompileMessage const & Rhs) const
```

AST · строки 27–30

```
29 Возвращает Type == Rhs.Type && Text == Rhs.Text && VirtualFilePath == Rhs.VirtualFilePath && RealFilePath == Rhs.RealFilePath && Line == Rhs.Line && ColumnStart == Rhs.ColumnStart && ColumnEnd == Rhs.ColumnEnd
```

<a id="sym-601804"></a>

## FComputeKernelPermutationBool::FComputeKernelPermutationBool

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeKernelPermutationSet.h, строка 18 · prototype

```
FComputeKernelPermutationBool::FComputeKernelPermutationBool()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-601805"></a>

## FComputeKernelPermutationBool::FComputeKernelPermutationBool

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeKernelPermutationSet.h, строка 20 · function

```
FComputeKernelPermutationBool::FComputeKernelPermutationBool(FString InName,bool InValue)
```

AST · строки 20–24

```
21 Инициализирует — : Name(MoveTemp(InName)) , Value(InValue)
23 Пустое тело функции.
```

<a id="sym-601806"></a>

## FComputeKernelDefinition::FComputeKernelDefinition

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeKernelPermutationSet.h, строка 48 · prototype

```
FComputeKernelDefinition::FComputeKernelDefinition()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-601807"></a>

## FComputeKernelDefinition::FComputeKernelDefinition

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeKernelPermutationSet.h, строка 50 · function

```
FComputeKernelDefinition::FComputeKernelDefinition(FString InSymbol,FString InDefine=FString ())
```

AST · строки 50–54

```
51 Инициализирует — : Symbol(MoveTemp(InSymbol)) , Define(MoveTemp(InDefine))
53 Пустое тело функции.
```

<a id="sym-601808"></a>

## FComputeKernelPermutationVector::AddPermutation

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeKernelPermutationVector.h, строка 36 · prototype

```
UE_API void FComputeKernelPermutationVector::AddPermutation(FString const & Name,uint32 NumValues)
```

[Разбор связанной реализации](symbols-0602.md#sym-601569)

Комментарий исходника

```
Add a permutation to the vector.
```

<a id="sym-601809"></a>

## FComputeKernelPermutationVector::AddPermutationSet

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeKernelPermutationVector.h, строка 39 · prototype

```
UE_API void FComputeKernelPermutationVector::AddPermutationSet(struct FComputeKernelPermutationSet const & PermutationSet)
```

[Разбор связанной реализации](symbols-0602.md#sym-601570)

Комментарий исходника

```
Add a permutation to the vector.
```

<a id="sym-601810"></a>

## FComputeKernelPermutationVector::GetPermutationBits

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeKernelPermutationVector.h, строка 42 · prototype

```
UE_API uint32 FComputeKernelPermutationVector::GetPermutationBits(FString const & Name,uint32 Value) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601572)

Комментарий исходника

```
Get the permutation bits for a given Name and Value.
```

<a id="sym-601811"></a>

## FComputeKernelPermutationVector::GetPermutationBits

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeKernelPermutationVector.h, строка 43 · prototype

```
UE_API uint32 FComputeKernelPermutationVector::GetPermutationBits(FString const & Name,uint32 PrecomputedNameHash,uint32 Value) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601571)

<a id="sym-601812"></a>

## UComputeKernelSource::GetSource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeKernelSource.h, строка 25 · prototype

```
FString UComputeKernelSource::GetSource() const
```

Явное объявление · строки 25–25

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-601813"></a>

## UComputeKernelSourceWithText::GetSource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeKernelSource.h, строка 74 · prototype

```
UE_API FString UComputeKernelSourceWithText::GetSource() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601648)

Комментарий исходника

```
~ Begin UComputeKernelSource Interface.
```

<a id="sym-601814"></a>

## ComputeFramework::AddParamForType

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeMetadataBuilder.h, строка 15 · prototype

```
void ComputeFramework::AddParamForType(FShaderParametersMetadataBuilder & InOutBuilder,TCHAR const * InName,FShaderValueTypeHandle const & InValueType,TArray<FShaderParametersMetadata * > & OutNestedStructs)
```

[Разбор связанной реализации](symbols-0602.md#sym-601650)

<a id="sym-601815"></a>

## ComputeFramework::FTypeMetaData::FTypeMetaData

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeMetadataBuilder.h, строка 20 · prototype

```
UE_API ComputeFramework::FTypeMetaData::FTypeMetaData(FShaderValueTypeHandle InType)
```

[Разбор связанной реализации](symbols-0602.md#sym-601651)

<a id="sym-601816"></a>

## ComputeFramework::FTypeMetaData::FTypeMetaData

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeMetadataBuilder.h, строка 21 · prototype

```
ComputeFramework::FTypeMetaData::FTypeMetaData(const FTypeMetaData & InOther)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-601817"></a>

## ComputeFramework::FTypeMetaData::operator =

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeMetadataBuilder.h, строка 22 · prototype

```
FTypeMetaData & ComputeFramework::FTypeMetaData::operator =(const FTypeMetaData & InOther)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-601818"></a>

## ComputeFramework::FTypeMetaData::~FTypeMetaData

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeMetadataBuilder.h, строка 23 · prototype

```
UE_API ComputeFramework::FTypeMetaData::~FTypeMetaData()
```

[Разбор связанной реализации](symbols-0602.md#sym-601652)

<a id="sym-601819"></a>

## UComputeSource::GetSource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeSource.h, строка 19 · function

```
FString UComputeSource::GetSource() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает FString()
```

<a id="sym-601820"></a>

## UComputeSource::GetVirtualPath

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ComputeSource.h, строка 21 · function

```
FString UComputeSource::GetVirtualPath() const
```

AST · строки 21–21

```
21 Возвращает FString::Printf(TEXT("/Engine/Generated/%s.ush"), *GetPathName())
```

<a id="sym-601821"></a>

## FShaderValueTypeHandle::IsValid

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 81 · function

```
bool FShaderValueTypeHandle::IsValid() const
```

Результат определяет оператор != для левого операнда ValueTypePtr и правого операнда nullptr.

AST · строки 81–84

```
83 Возвращает ValueTypePtr != nullptr
```

<a id="sym-601822"></a>

## FShaderValueTypeHandle::operator bool

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 86 · function

```
FShaderValueTypeHandle::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–89

```
88 Возвращает IsValid()
```

<a id="sym-601823"></a>

## FShaderValueTypeHandle::operator ->

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 91 · function

```
const FShaderValueType * FShaderValueTypeHandle::operator ->() const
```

AST · строки 91–94

```
93 Возвращает ValueTypePtr
```

<a id="sym-601824"></a>

## FShaderValueTypeHandle::operator *

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 96 · function

```
const FShaderValueType & FShaderValueTypeHandle::operator *() const
```

Границы Ctags · строки 96–99

```
98 Возвращает *ValueTypePtr
```

<a id="sym-601825"></a>

## FShaderValueTypeHandle::operator ==

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 101 · function

```
bool FShaderValueTypeHandle::operator ==(const FShaderValueTypeHandle & InOther) const
```

Результат определяет оператор == для левого операнда ValueTypePtr и правого операнда InOther.ValueTypePtr.

AST · строки 101–104

```
103 Возвращает ValueTypePtr == InOther.ValueTypePtr
```

<a id="sym-601826"></a>

## FShaderValueTypeHandle::operator !=

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 106 · function

```
bool FShaderValueTypeHandle::operator !=(const FShaderValueTypeHandle & InOther) const
```

Результат определяет оператор != для левого операнда ValueTypePtr и правого операнда InOther.ValueTypePtr.

AST · строки 106–109

```
108 Возвращает ValueTypePtr != InOther.ValueTypePtr
```

<a id="sym-601827"></a>

## FShaderValueTypeHandle::Serialize

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 111 · prototype

```
bool FShaderValueTypeHandle::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0602.md#sym-601663)

<a id="sym-601828"></a>

## operator <<

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 114 · prototype

```
FArchive & operator <<(FArchive & InArchive,FShaderValueTypeHandle & InHandle)
```

[Разбор связанной реализации](symbols-0602.md#sym-601680)

<a id="sym-601829"></a>

## FShaderValueContainer::FShaderValueContainer

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 143 · prototype

```
FShaderValueContainer::FShaderValueContainer()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-601830"></a>

## FShaderValueContainer::FShaderValueContainer

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 145 · function

```
FShaderValueContainer::FShaderValueContainer(int32 InShaderValueSize,int32 InNumArrays)
```

AST · строки 145–149

```
147 Вызывает ShaderValue.SetNumUninitialized(InShaderValueSize)
148 Вызывает ArrayList.AddDefaulted(InNumArrays)
```

<a id="sym-601831"></a>

## FShaderValueContainer::IsSameType

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 151 · function

```
bool FShaderValueContainer::IsSameType(const FShaderValueContainer & A,const FShaderValueContainer & B)
```

AST · строки 151–154

```
153 Возвращает A.ShaderValue.Num() == B.ShaderValue.Num() && A.ArrayList.Num() == B.ArrayList.Num()
```

<a id="sym-601832"></a>

## FShaderValueContainer::IsValid

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 156 · function

```
bool FShaderValueContainer::IsValid() const
```

AST · строки 156–159

```
158 Возвращает ShaderValue.Num() > 0 || ArrayList.Num() > 0
```

<a id="sym-601833"></a>

## FShaderValueContainer::Reset

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 160 · function

```
void FShaderValueContainer::Reset()
```

AST · строки 160–164

```
162 Вызывает ShaderValue.Reset()
163 Вызывает ArrayList.Reset()
```

<a id="sym-601834"></a>

## FShaderValueContainerView::FShaderValueContainerView

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 172 · function

```
FShaderValueContainerView::FShaderValueContainerView(TArrayView<uint8> InShaderValue,TArrayView<FArrayShaderValue> InArrayList)
```

AST · строки 172–176

```
174 Инициализирует — : ShaderValue(InShaderValue), ArrayList(InArrayList)
176 Пустое тело функции.
```

<a id="sym-601835"></a>

## FShaderValueContainerView::FShaderValueContainerView

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 178 · function

```
FShaderValueContainerView::FShaderValueContainerView(TArrayView<uint8> InShaderValue)
```

AST · строки 178–179

```
178 Инициализирует — : ShaderValue(InShaderValue)
179 Пустое тело функции.
```

<a id="sym-601836"></a>

## FShaderValueContainerView::FShaderValueContainerView

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 181 · function

```
FShaderValueContainerView::FShaderValueContainerView(FShaderValueContainer & InValue)
```

AST · строки 181–183

```
181 Инициализирует — : ShaderValue(InValue.ShaderValue), ArrayList(InValue.ArrayList)
183 Пустое тело функции.
```

<a id="sym-601837"></a>

## FShaderValueType::FStructElement::FStructElement

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 195 · prototype

```
FShaderValueType::FStructElement::FStructElement()
```

Явное объявление · строки 195–195

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-601838"></a>

## FShaderValueType::FStructElement::FStructElement

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 196 · function

```
FShaderValueType::FStructElement::FStructElement(FName InName,FShaderValueTypeHandle InType)
```

AST · строки 196–197

```
197 Инициализирует — : Name(InName), Type(InType)
197 Пустое тело функции.
```

<a id="sym-601839"></a>

## FShaderValueType::FStructElement::operator ==

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 199 · function

```
bool FShaderValueType::FStructElement::operator ==(const FStructElement & InOther) const
```

AST · строки 199–202

```
201 Возвращает Name == InOther.Name && Type.ValueTypePtr == InOther.Type.ValueTypePtr
```

<a id="sym-601840"></a>

## FShaderValueType::FStructElement::operator !=

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 204 · function

```
bool FShaderValueType::FStructElement::operator !=(const FStructElement & InOther) const
```

AST · строки 204–204

```
204 Возвращает !(*this == InOther)
```

<a id="sym-601841"></a>

## FShaderValueType::Get

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 215 · prototype

```
UE_API FShaderValueTypeHandle FShaderValueType::Get(EShaderFundamentalType InType)
```

[Разбор связанной реализации](symbols-0602.md#sym-601664)

Комментарий исходника

```
Returns a scalar value type. If the fundamental type given is invalid for scalar values 
(e.g. struct), then this function returns a nullptr.
```

<a id="sym-601842"></a>

## FShaderValueType::Get

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 221 · prototype

```
UE_API FShaderValueTypeHandle FShaderValueType::Get(EShaderFundamentalType InType,int32 InElemCount)
```

[Разбор связанной реализации](symbols-0602.md#sym-601665)

Комментарий исходника

```
Returns a vector value type. InElemCount can be any value between 1-4. If the type 
given is invalid for scalar values (e.g. struct) or InElemCount is out of range, then 
this function returns a nullptr.
```

<a id="sym-601843"></a>

## FShaderValueType::Get

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 224 · prototype

```
UE_API FShaderValueTypeHandle FShaderValueType::Get(EShaderFundamentalType InType,int32 InRowCount,int32 InColumnCount)
```

[Разбор связанной реализации](symbols-0602.md#sym-601666)

Комментарий исходника

```
Constructor for vector values. InElemCount can be any value between 1-4
```

<a id="sym-601844"></a>

## FShaderValueType::Get

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 227 · prototype

```
UE_API FShaderValueTypeHandle FShaderValueType::Get(FName InName,std::initializer_list<FStructElement> InStructElements)
```

[Разбор связанной реализации](symbols-0602.md#sym-601667)

Комментарий исходника

```
Constructor for struct types
```

<a id="sym-601845"></a>

## FShaderValueType::Get

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 230 · prototype

```
UE_API FShaderValueTypeHandle FShaderValueType::Get(FName InName,const TArray<FStructElement> & InStructElements)
```

[Разбор связанной реализации](symbols-0602.md#sym-601668)

Комментарий исходника

```
Constructor for struct types
```

<a id="sym-601846"></a>

## FShaderValueType::MakeDynamicArrayType

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 233 · prototype

```
UE_API FShaderValueTypeHandle FShaderValueType::MakeDynamicArrayType(const FShaderValueTypeHandle & InElementType)
```

[Разбор связанной реализации](symbols-0602.md#sym-601669)

Комментарий исходника

```
Construct an array type from an existing type
```

<a id="sym-601847"></a>

## FShaderValueType::FromString

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 238 · prototype

```
UE_API FShaderValueTypeHandle FShaderValueType::FromString(const FString & InTypeDecl)
```

[Разбор связанной реализации](symbols-0602.md#sym-601670)

Комментарий исходника

```
Parses the given string section and tries to convert to a shader value type.
 NOTE: Does not work on structs.
```

<a id="sym-601848"></a>

## FShaderValueType::operator ==

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 241 · prototype

```
UE_API bool FShaderValueType::operator ==(const FShaderValueType & InOtherType) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601672)

Комментарий исходника

```
Returns true if this type and the other type are exactly equal.
```

<a id="sym-601849"></a>

## FShaderValueType::operator !=

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 244 · function

```
bool FShaderValueType::operator !=(const FShaderValueType & InOtherType) const
```

AST · строки 244–247

```
246 Возвращает !(*this == InOtherType)
```

<a id="sym-601850"></a>

## FShaderValueType::ToString

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 253 · prototype

```
UE_API FString FShaderValueType::ToString(const FName & InStructTypeNameOverride={}) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601674)

Комментарий исходника

```
Returns the type name as a string (e.g. 'vector2', 'matrix2x3' or 'struct_name') for 
use in variable declarations.
```

<a id="sym-601851"></a>

## FShaderValueType::GetTypeDeclaration

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 256 · prototype

```
UE_API FString FShaderValueType::GetTypeDeclaration(const TMap<FName,FName> & InNamesToReplace={},bool bCommentPaddings=false) const
```

[Разбор связанной реализации](symbols-0602.md#sym-601675)

Комментарий исходника

```
Returns the type declaration if this type is a struct, or the empty string if not.
```

<a id="sym-601852"></a>

## FShaderValueType::GetMemberStructTypes

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 259 · prototype

```
UE_API TArray<FShaderValueTypeHandle> FShaderValueType::GetMemberStructTypes() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601676)

Комментарий исходника

```
Returns the all the struct types used in this type if the type is a struct.
```

<a id="sym-601853"></a>

## FShaderValueType::GetResourceElementSize

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 264 · prototype

```
UE_API int32 FShaderValueType::GetResourceElementSize() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601678)

Комментарий исходника

```
Returns the size in bytes required to hold one element of this type using HLSL sizing
(which may be different from packed sizing in C++).
```

<a id="sym-601854"></a>

## FShaderValueType::GetZeroValueAsString

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 269 · prototype

```
UE_API FString FShaderValueType::GetZeroValueAsString() const
```

[Разбор связанной реализации](symbols-0602.md#sym-601679)

Комментарий исходника

```
Returns a zero value for the type as a string, suitable for use as a constant in HLSL
code.
```

<a id="sym-601855"></a>

## FShaderValueType::GetOrCreate

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 297 · prototype

```
UE_API FShaderValueTypeHandle FShaderValueType::GetOrCreate(FShaderValueType && InValueType)
```

[Разбор связанной реализации](symbols-0602.md#sym-601671)

<a id="sym-601856"></a>

## GetTypeHash

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 304 · prototype

```
uint32 GetTypeHash(const FShaderValueType & InShaderValueType)
```

[Разбор связанной реализации](symbols-0602.md#sym-601673)

Комментарий исходника

```
A hashing function to allow the FShaderValueType class to be used with hashing containers (e.g.
TSet or TMap).
```

<a id="sym-601857"></a>

## FShaderParamTypeDefinition::ParseFundamental

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 313 · prototype

```
UE_API EShaderFundamentalType FShaderParamTypeDefinition::ParseFundamental(const FString & Str)
```

Реализация для этой записи пока не установлена.

<a id="sym-601858"></a>

## FShaderParamTypeDefinition::ParseDimension

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 317 · prototype

```
UE_API EShaderFundamentalDimensionType FShaderParamTypeDefinition::ParseDimension(const FString & Str)
```

Реализация для этой записи пока не установлена.

<a id="sym-601859"></a>

## FShaderParamTypeDefinition::ParseVectorDimension

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 321 · prototype

```
UE_API uint8 FShaderParamTypeDefinition::ParseVectorDimension(const FString & Str)
```

Реализация для этой записи пока не установлена.

<a id="sym-601860"></a>

## FShaderParamTypeDefinition::ParseMatrixDimension

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 325 · prototype

```
UE_API FIntVector2 FShaderParamTypeDefinition::ParseMatrixDimension(const FString & Str)
```

Реализация для этой записи пока не установлена.

<a id="sym-601861"></a>

## FShaderParamTypeDefinition::ParseResource

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 329 · prototype

```
UE_API EShaderResourceType FShaderParamTypeDefinition::ParseResource(const FString & Str)
```

[Разбор связанной реализации](symbols-0602.md#sym-601682)

<a id="sym-601862"></a>

## FShaderParamTypeDefinition::IsAnyBufferType

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 356 · function

```
bool FShaderParamTypeDefinition::IsAnyBufferType() const
```

AST · строки 356–362

```
358 Возвращает ResourceType == EShaderResourceType::Buffer || ResourceType == EShaderResourceType::ByteAddressBuffer || ResourceType == EShaderResourceType::StructuredBuffer
```

<a id="sym-601863"></a>

## FShaderParamTypeDefinition::IsAnyTextureType

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 364 · function

```
bool FShaderParamTypeDefinition::IsAnyTextureType() const
```

AST · строки 364–371

```
366 Возвращает ResourceType == EShaderResourceType::Texture1D || ResourceType == EShaderResourceType::Texture2D || ResourceType == EShaderResourceType::Texture3D || ResourceType == EShaderResourceType::TextureCube
```

<a id="sym-601864"></a>

## FShaderParamTypeDefinition::IsValid

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 374 · function

```
bool FShaderParamTypeDefinition::IsValid() const
```

AST · строки 374–406

```
376 Если (!ValueType)
378   Возвращает false
381 Если (ValueType->Type == EShaderFundamentalType::Struct && ValueType->DimensionType != EShaderFundamentalDimensionType::Scalar)
384   Возвращает false
387 Если (IsAnyTextureType() && ValueType->Type == EShaderFundamentalType::Struct)
390   Возвращает false
393 Если (IsAnyTextureType() && ValueType->DimensionType == EShaderFundamentalDimensionType::Matrix)
396   Возвращает false
399 Если ((IsAnyBufferType() || IsAnyTextureType()) && BindingType == EShaderParamBindingType::ConstantParameter)
402   Возвращает false
405 Возвращает true
```

<a id="sym-601865"></a>

## FShaderParamTypeDefinition::ResetTypeDeclaration

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 408 · prototype

```
UE_API void FShaderParamTypeDefinition::ResetTypeDeclaration()
```

[Разбор связанной реализации](symbols-0602.md#sym-601683)

<a id="sym-601866"></a>

## FShaderFunctionDefinition::SetName

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 433 · prototype

```
UE_API FShaderFunctionDefinition & FShaderFunctionDefinition::SetName(FString InName)
```

[Разбор связанной реализации](symbols-0602.md#sym-601685)

<a id="sym-601867"></a>

## FShaderFunctionDefinition::AddParam

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 434 · prototype

```
UE_API FShaderFunctionDefinition & FShaderFunctionDefinition::AddParam(FShaderValueTypeHandle InValueType,EShaderParamModifier InModifier=EShaderParamModifier::None)
```

[Разбор связанной реализации](symbols-0602.md#sym-601686)

<a id="sym-601868"></a>

## FShaderFunctionDefinition::AddParam

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 435 · prototype

```
UE_API FShaderFunctionDefinition & FShaderFunctionDefinition::AddParam(EShaderFundamentalType InType,int32 InRowCount=0,int32 InColumnCount=0,EShaderParamModifier InModifier=EShaderParamModifier::None)
```

[Разбор связанной реализации](symbols-0602.md#sym-601687)

<a id="sym-601869"></a>

## FShaderFunctionDefinition::AddReturnType

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 436 · prototype

```
UE_API FShaderFunctionDefinition & FShaderFunctionDefinition::AddReturnType(FShaderValueTypeHandle InValueType)
```

[Разбор связанной реализации](symbols-0602.md#sym-601688)

<a id="sym-601870"></a>

## FShaderFunctionDefinition::AddReturnType

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParamTypeDefinition.h, строка 437 · prototype

```
UE_API FShaderFunctionDefinition & FShaderFunctionDefinition::AddReturnType(EShaderFundamentalType InType,int32 InRowCount=0,int32 InColumnCount=0)
```

[Разбор связанной реализации](symbols-0602.md#sym-601689)

<a id="sym-601871"></a>

## FShaderParametersMetadataAllocations::FShaderParametersMetadataAllocations

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParameterMetadataAllocation.h, строка 25 · prototype

```
FShaderParametersMetadataAllocations::FShaderParametersMetadataAllocations()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-601872"></a>

## FShaderParametersMetadataAllocations::FShaderParametersMetadataAllocations

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParameterMetadataAllocation.h, строка 26 · prototype

```
FShaderParametersMetadataAllocations::FShaderParametersMetadataAllocations(FShaderParametersMetadataAllocations & Other)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-601873"></a>

## FShaderParametersMetadataAllocations::~FShaderParametersMetadataAllocations

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/Public/ComputeFramework/ShaderParameterMetadataAllocation.h, строка 27 · prototype

```
UE_API FShaderParametersMetadataAllocations::~FShaderParametersMetadataAllocations()
```

[Разбор связанной реализации](symbols-0602.md#sym-601690)

<a id="sym-601874"></a>

## FComputeFrameworkCompilationTick::GetTickableTickType

Plugins/Runtime/ComputeFramework/Source/ComputeFrameworkEditor/Private/ComputeFramework/ComputeFrameworkCompilationTick.h, строка 11 · function

```
ETickableTickType FComputeFrameworkCompilationTick::GetTickableTickType() const
```

AST · строки 11–14

```
13 Возвращает ETickableTickType::Always
```

<a id="sym-601875"></a>

## FComputeFrameworkCompilationTick::GetStatId

Plugins/Runtime/ComputeFramework/Source/ComputeFrameworkEditor/Private/ComputeFramework/ComputeFrameworkCompilationTick.h, строка 16 · function

```
TStatId FComputeFrameworkCompilationTick::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FComputeFrameworkCompilationTick, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FComputeFrameworkCompilationTick, STATGROUP_Tickables)
```

<a id="sym-601876"></a>

## FComputeFrameworkCompilationTick::Tick

Plugins/Runtime/ComputeFramework/Source/ComputeFrameworkEditor/Private/ComputeFramework/ComputeFrameworkCompilationTick.h, строка 21 · prototype

```
void FComputeFrameworkCompilationTick::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0602.md#sym-601879)

<a id="sym-601877"></a>

## FComputeFrameworkEditorModule::StartupModule

Plugins/Runtime/ComputeFramework/Source/ComputeFrameworkEditor/Private/ComputeFramework/ComputeFrameworkEditorModule.h, строка 11 · prototype

```
void FComputeFrameworkEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0602.md#sym-601880)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-601878"></a>

## FComputeFrameworkEditorModule::ShutdownModule

Plugins/Runtime/ComputeFramework/Source/ComputeFrameworkEditor/Private/ComputeFramework/ComputeFrameworkEditorModule.h, строка 12 · prototype

```
void FComputeFrameworkEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0602.md#sym-601881)

<a id="sym-601879"></a>

## FComputeFrameworkCompilationTick::Tick

Plugins/Runtime/ComputeFramework/Source/ComputeFrameworkEditor/Private/ComputeFrameworkCompilationTick.cpp, строка 7 · function

```
void FComputeFrameworkCompilationTick::Tick(float DeltaSeconds)
```

Передаёт управление ComputeFramework::TickCompilation с аргументами DeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает ComputeFramework::TickCompilation(DeltaSeconds)
```

<a id="sym-601880"></a>

## FComputeFrameworkEditorModule::StartupModule

Plugins/Runtime/ComputeFramework/Source/ComputeFrameworkEditor/Private/ComputeFrameworkEditorModule.cpp, строка 8 · function

```
void FComputeFrameworkEditorModule::StartupModule()
```

AST · строки 8–11

```
10 Записывает в TickObject значение MakeUnique<FComputeFrameworkCompilationTick>()
```

<a id="sym-601881"></a>

## FComputeFrameworkEditorModule::ShutdownModule

Plugins/Runtime/ComputeFramework/Source/ComputeFrameworkEditor/Private/ComputeFrameworkEditorModule.cpp, строка 13 · function

```
void FComputeFrameworkEditorModule::ShutdownModule()
```

Выполняет присваивание TickObject из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в TickObject значение nullptr
```

<a id="sym-601882"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/Internal/ComputeFramework/EditableComputeGraph.h, строка 13 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnComputeGraphCompileOutput,TArray<FComputeKernelCompileMessage> const &)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnComputeGraphCompileOutput,TArray<FComputeKernelCompileMessage> const &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-601883"></a>

## UEditableComputeGraph::GetGraphDescription

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/Internal/ComputeFramework/EditableComputeGraph.h, строка 129 · function

```
FComputeGraphDesc const & UEditableComputeGraph::GetGraphDescription() const
```

Границы Ctags · строки 129–129

```
129 Возвращает GraphDescription
```

<a id="sym-601884"></a>

## UEditableComputeGraph::GetGraphDescription

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/Internal/ComputeFramework/EditableComputeGraph.h, строка 130 · function

```
FComputeGraphDesc & UEditableComputeGraph::GetGraphDescription()
```

Границы Ctags · строки 130–130

```
130 Возвращает GraphDescription
```

<a id="sym-601885"></a>

## UEditableComputeGraph::RebuildGraph

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/Internal/ComputeFramework/EditableComputeGraph.h, строка 133 · prototype

```
UE_API void UEditableComputeGraph::RebuildGraph()
```

[Разбор связанной реализации](symbols-0602.md#sym-601896)

Комментарий исходника

```
Rebuild the compute graph topology and trigger shader compilation. Called by the asset editor Compile button.
```

<a id="sym-601886"></a>

## UEditableComputeGraph::PostInitProperties

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/Internal/ComputeFramework/EditableComputeGraph.h, строка 140 · prototype

```
void UEditableComputeGraph::PostInitProperties()
```

[Разбор связанной реализации](symbols-0602.md#sym-601891)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-601887"></a>

## UEditableComputeGraph::PostEditChangeProperty

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/Internal/ComputeFramework/EditableComputeGraph.h, строка 141 · prototype

```
void UEditableComputeGraph::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0602.md#sym-601893)

<a id="sym-601888"></a>

## UEditableComputeGraph::PostTransacted

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/Internal/ComputeFramework/EditableComputeGraph.h, строка 142 · prototype

```
void UEditableComputeGraph::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0602.md#sym-601894)

<a id="sym-601889"></a>

## UEditableComputeGraph::OnKernelCompilationComplete

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/Internal/ComputeFramework/EditableComputeGraph.h, строка 146 · prototype

```
void UEditableComputeGraph::OnKernelCompilationComplete(int32 InKernelIndex,FComputeKernelCompileResults const & InCompileResults)
```

[Разбор связанной реализации](symbols-0602.md#sym-601895)

Комментарий исходника

```
~ Begin UComputeGraph Interface.
```

<a id="sym-601890"></a>

## UEditableComputeGraph::Rebuild

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/Internal/ComputeFramework/EditableComputeGraph.h, строка 151 · prototype

```
void UEditableComputeGraph::Rebuild()
```

[Разбор связанной реализации](symbols-0602.md#sym-601897)

Комментарий исходника

```
Translates GraphDescription into a UComputeGraph topology and submits kernels for compilation.
```

<a id="sym-601891"></a>

## UEditableComputeGraph::PostInitProperties

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/Private/EditableComputeGraph.cpp, строка 17 · function

```
void UEditableComputeGraph::PostInitProperties()
```

AST · строки 17–40

```
19 Вызывает Super::PostInitProperties()
21 Если (!HasAnyFlags(RF_ClassDefaultObject))
24   Если (GraphDescription.BindingObjects.Num() == 0)
26     Объявляет — FComputeGraphDataBindingObjectDesc& BindingObject = GraphDescription.BindingObjects.AddDefaulted_GetRef();
27     Записывает в BindingObject.Name значение FName(TEXT("Binding"))
28     Записывает в BindingObject.Type значение USceneComponent::StaticClass()
31   Объявляет — const bool bHasDispatch = GraphDescription.DataInterfaces.ContainsByPredicate([](FComputeGraphDataInterfaceDesc const& D) { return D.Type == UComputeDataInterfaceDispatch::StaticClass(); });
32   Если (!bHasDispatch)
34     Объявляет — FComputeGraphDataInterfaceDesc& Dispatch = GraphDescription.DataInterfaces.AddDefaulted_GetRef();
35     Записывает в Dispatch.Name значение FName(TEXT("Dispatch"))
36     Записывает в Dispatch.BindingObjectName значение GraphDescription.BindingObjects[0].Name
37     Записывает в Dispatch.Type значение UComputeDataInterfaceDispatch::StaticClass()
```

<a id="sym-601892"></a>

## UEditableComputeGraph::PostInitProperties::__anon227f9f5f0102

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/Private/EditableComputeGraph.cpp, строка 31 · function

```
UEditableComputeGraph::PostInitProperties::__anon227f9f5f0102(FComputeGraphDataInterfaceDesc const& D)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — []
31 Возвращает D.Type == UComputeDataInterfaceDispatch::StaticClass()
```

<a id="sym-601893"></a>

## UEditableComputeGraph::PostEditChangeProperty

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/Private/EditableComputeGraph.cpp, строка 42 · function

```
void UEditableComputeGraph::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 42–73

```
44 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
46 Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.Property)
48   Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UEditableComputeGraph, GraphDescription))
53     Объявляет — static const FName Name("Name");
54     Если (PropertyChangedEvent.Property->GetFName() != Name)
56       Вызывает OnCompileOutputChanged.Broadcast({})
57       Вызывает Rebuild()
58       Объявляет — FString ValidationErrors;
59       Если (!ValidateGraph(&ValidationErrors))
61         Объявляет — FComputeKernelCompileMessage Msg;
62         Записывает в Msg.Type значение FComputeKernelCompileMessage::EMessageType::Error
63         Записывает в Msg.Text значение ValidationErrors.TrimEnd()
64         Вызывает OnCompileOutputChanged.Broadcast({ Msg })
66       Иначе
68         Вызывает UpdateResources()
```

<a id="sym-601894"></a>

## UEditableComputeGraph::PostTransacted

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/Private/EditableComputeGraph.cpp, строка 75 · function

```
void UEditableComputeGraph::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 75–82

```
77 Вызывает Super::PostTransacted(TransactionEvent)
78 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
80   Вызывает RebuildGraph()
```

<a id="sym-601895"></a>

## UEditableComputeGraph::OnKernelCompilationComplete

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/Private/EditableComputeGraph.cpp, строка 84 · function

```
void UEditableComputeGraph::OnKernelCompilationComplete(int32 InKernelIndex,FComputeKernelCompileResults const & InCompileResults)
```

AST · строки 84–102

```
86 Объявляет — const FName KernelName = KernelIndexToName.IsValidIndex(InKernelIndex) ? KernelIndexToName[InKernelIndex] : NAME_None;
87 Если (KernelName.IsNone() || InCompileResults.Messages.IsEmpty())
89   Вызывает OnCompileOutputChanged.Broadcast(InCompileResults.Messages)
90   Завершает вызов без значения
94 Объявляет — const FString Prefix = FString::Printf(TEXT("[%s] "), *KernelName.ToString());
95 Объявляет — TArray<FComputeKernelCompileMessage> Tagged = InCompileResults.Messages;
96 Перебор — for (FComputeKernelCompileMessage& Msg : Tagged)
98   Записывает в Msg.Text значение Prefix + Msg.Text
101 Вызывает OnCompileOutputChanged.Broadcast(Tagged)
```

<a id="sym-601896"></a>

## UEditableComputeGraph::RebuildGraph

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/Private/EditableComputeGraph.cpp, строка 104 · function

```
void UEditableComputeGraph::RebuildGraph()
```

AST · строки 104–118

```
106 Вызывает OnCompileOutputChanged.Broadcast({})
107 Вызывает Rebuild()
108 Объявляет — FString ValidationErrors;
109 Если (!ValidateGraph(&ValidationErrors))
111   Объявляет — FComputeKernelCompileMessage Msg;
112   Записывает в Msg.Type значение FComputeKernelCompileMessage::EMessageType::Error
113   Записывает в Msg.Text значение ValidationErrors.TrimEnd()
114   Вызывает OnCompileOutputChanged.Broadcast({ Msg })
115   Завершает вызов без значения
117 Вызывает UpdateResources()
```

<a id="sym-601897"></a>

## UEditableComputeGraph::Rebuild

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/Private/EditableComputeGraph.cpp, строка 120 · function

```
void UEditableComputeGraph::Rebuild()
```

AST · строки 120–205

```
122 Объявляет — FComputeGraphBuilder Builder;
125 Вызывает KernelIndexToName.Reset()
126 Объявляет — TMap<FName, FKernelHandle> KernelHandleMap;
127 Перебор — for (FComputeGraphKernelDesc const& KernelDesc : GraphDescription.Kernels)
129   Если (KernelDesc.Name.IsNone() || KernelDesc.SourceText.IsEmpty() || KernelDesc.EntryPoint.IsEmpty())
131     Переходит к следующей итерации — continue;
134   Объявляет — UComputeKernelSourceWithText* Source = NewObject<UComputeKernelSourceWithText>(this);
135   Записывает в Source->SourceText значение KernelDesc.SourceText
136   Записывает в Source->EntryPoint значение KernelDesc.EntryPoint
137   Записывает в Source->GroupSize значение KernelDesc.GroupSize
139   Вызывает KernelHandleMap.Add(KernelDesc.Name, Builder.AddKernel(Source, KernelDesc.Name))
140   Вызывает KernelIndexToName.Add(KernelDesc.Name)
144 Объявляет — TMap<FName, UClass*> BindingClassMap;
145 Перебор — for (FComputeGraphDataBindingObjectDesc const& BindingObjectDesc : GraphDescription.BindingObjects)
147   Если (!BindingObjectDesc.Name.IsNone() && BindingObjectDesc.Type)
149     Вызывает BindingClassMap.Add(BindingObjectDesc.Name, BindingObjectDesc.Type)
154 Объявляет — TMap<FName, FInterfaceHandle> InterfaceHandleMap;
155 Перебор — for (FComputeGraphDataInterfaceDesc& InterfaceDesc : GraphDescription.DataInterfaces)
157   Если (InterfaceDesc.BindingObjectName.IsNone() || InterfaceDesc.Type == nullptr)
159     Переходит к следующей итерации — continue;
162   Объявляет — UClass* BindingClass = BindingClassMap.FindRef(InterfaceDesc.BindingObjectName);
163   Если (!BindingClass)
165     Переходит к следующей итерации — continue;
169   Если (InterfaceDesc.Type->ChildProperties)
171     Если (!InterfaceDesc.Settings || !InterfaceDesc.Settings->IsA(InterfaceDesc.Type))
173       Записывает в InterfaceDesc.Settings значение NewObject<UComputeDataInterface>(this, InterfaceDesc.Type)
176   Иначе
178     Записывает в InterfaceDesc.Settings значение nullptr
181   Объявляет — UComputeDataInterface* DataInterface = InterfaceDesc.Settings ? DuplicateObject<UComputeDataInterface>(InterfaceDesc.Settings, this) : NewObject<UComputeDataInterface>(this, InterfaceDesc.Type);
185   Вызывает InterfaceHandleMap.Add(InterfaceDesc.Name, Builder.AddDataInterface(DataInterface, BindingClass, InterfaceDesc.Name))
189 Перебор — for (FComputeGraphKernelDesc const& KernelDesc : GraphDescription.Kernels)
191   Объявляет — const FKernelHandle KernelHandle = KernelHandleMap.FindRef(KernelDesc.Name);
193   Перебор — for (FKernelPin const& Pin : KernelDesc.Inputs)
195     Вызывает Builder.ConnectInput(KernelHandle, Pin.KernelFunctionName, InterfaceHandleMap.FindRef(Pin.DataInterfaceName), Pin.DataInterfaceFunctionName)
198   Перебор — for (FKernelPin const& Pin : KernelDesc.Outputs)
200     Вызывает Builder.ConnectOutput(KernelHandle, Pin.KernelFunctionName, InterfaceHandleMap.FindRef(Pin.DataInterfaceName), Pin.DataInterfaceFunctionName)
204 Вызывает Builder.Build(*this, *this)
```

<a id="sym-601898"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphHlslEditor.h, строка 12 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnComputeGraphHlslTextCommitted,FName,FString const &)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComputeGraphHlslTextCommitted,FName,FString const &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-601899"></a>

## DECLARE_DELEGATE

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphHlslEditor.h, строка 13 · prototype

```
DECLARE_DELEGATE(FOnComputeGraphHlslTextChanged)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComputeGraphHlslTextChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-601900"></a>

## DECLARE_DELEGATE

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphHlslEditor.h, строка 14 · prototype

```
DECLARE_DELEGATE(FOnComputeGraphHlslCompileRequested)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComputeGraphHlslCompileRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-601901"></a>

## SComputeGraphHlslEditor::SLATE_BEGIN_ARGS

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphHlslEditor.h, строка 24 · function

```
SComputeGraphHlslEditor::SLATE_BEGIN_ARGS(SComputeGraphHlslEditor)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-601902"></a>

## SComputeGraphHlslEditor::SLATE_ARGUMENT

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphHlslEditor.h, строка 25 · prototype

```
SComputeGraphHlslEditor::SLATE_ARGUMENT(UEditableComputeGraph *,Asset)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-601903"></a>

## SComputeGraphHlslEditor::SetActiveKernel

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphHlslEditor.h, строка 34 · prototype

```
void SComputeGraphHlslEditor::SetActiveKernel(FName KernelName)
```

[Разбор связанной реализации](symbols-0603.md#sym-602010)

Комментарий исходника

```
Switch the editor to display a different kernel's source text.
```

<a id="sym-601904"></a>

## SComputeGraphHlslEditor::SetBoundFunctions

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphHlslEditor.h, строка 37 · prototype

```
void SComputeGraphHlslEditor::SetBoundFunctions(TArray<FString> const & Names)
```

[Разбор связанной реализации](symbols-0603.md#sym-602011)

Комментарий исходника

```
Highlight the given DI_ function names with the bound-function colour.
```

<a id="sym-601905"></a>

## SComputeGraphHlslEditor::CommitCurrentText

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphHlslEditor.h, строка 40 · prototype

```
void SComputeGraphHlslEditor::CommitCurrentText()
```

[Разбор связанной реализации](symbols-0603.md#sym-602013)

Комментарий исходника

```
Flush any in-progress edit.
```

<a id="sym-601906"></a>

## SComputeGraphHlslEditor::OnKeyDown

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphHlslEditor.h, строка 44 · prototype

```
FReply SComputeGraphHlslEditor::OnKeyDown(FGeometry const & MyGeometry,FKeyEvent const & InKeyEvent)
```

[Разбор связанной реализации](symbols-0603.md#sym-602015)

Комментарий исходника

```
Override key down handler to intercept F8 for triggering a compile request.
```

<a id="sym-601907"></a>

## SComputeGraphHlslEditor::OnTextBoxKeyDown

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphHlslEditor.h, строка 46 · prototype

```
FReply SComputeGraphHlslEditor::OnTextBoxKeyDown(FGeometry const & MyGeometry,FKeyEvent const & InKeyEvent)
```

[Разбор связанной реализации](symbols-0603.md#sym-602016)

Комментарий исходника

```
First chance key handler wired to the text box to intercept Tab before Slate focus traversal.
```

<a id="sym-601908"></a>

## SComputeGraphHlslEditor::OnTextCommitted

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphHlslEditor.h, строка 49 · prototype

```
void SComputeGraphHlslEditor::OnTextCommitted(FText const & NewText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0603.md#sym-602012)

Комментарий исходника

```
Fires the commit delegate when the user finishes editing.
```

<a id="sym-601909"></a>

## SComputeGraphHlslEditor::OnTextChangedInternal

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphHlslEditor.h, строка 51 · prototype

```
void SComputeGraphHlslEditor::OnTextChangedInternal(FText const & NewText)
```

[Разбор связанной реализации](symbols-0603.md#sym-602014)

Комментарий исходника

```
Notifies the toolkit that the text has changed so it can mark the asset dirty.
```

<a id="sym-601910"></a>

## FComputeGraphHlslSyntaxHighlighter::Create

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphHlslSyntaxHighlighter.h, строка 16 · prototype

```
TSharedRef<FComputeGraphHlslSyntaxHighlighter> FComputeGraphHlslSyntaxHighlighter::Create(FSyntaxTextStyle const & InSyntaxTextStyle,FTextBlockStyle const & InBoundFunctionStyle)
```

[Разбор связанной реализации](symbols-0603.md#sym-602017)

Комментарий исходника

```
Creates the highlighter.
```

<a id="sym-601911"></a>

## FComputeGraphHlslSyntaxHighlighter::SetBoundFunctions

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphHlslSyntaxHighlighter.h, строка 19 · prototype

```
void FComputeGraphHlslSyntaxHighlighter::SetBoundFunctions(TArray<FString> const & Names)
```

[Разбор связанной реализации](symbols-0603.md#sym-602019)

Комментарий исходника

```
Update the set of bound DI_ function names and trigger a re-highlight.
```

<a id="sym-601912"></a>

## FComputeGraphHlslSyntaxHighlighter::ProcessTokenizedLine

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphHlslSyntaxHighlighter.h, строка 23 · prototype

```
FTextLayout::FNewLineData FComputeGraphHlslSyntaxHighlighter::ProcessTokenizedLine(ISyntaxTokenizer::FTokenizedLine const & TokenizedLine,int32 const & LineNumber,FString const & SourceString,EParseState & ParseState)
```

[Разбор связанной реализации](symbols-0603.md#sym-602020)

Комментарий исходника

```
Applies bound-function colouring on top of the base HLSL token styles.
```

<a id="sym-601913"></a>

## FComputeGraphHlslSyntaxHighlighter::FComputeGraphHlslSyntaxHighlighter

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphHlslSyntaxHighlighter.h, строка 31 · prototype

```
FComputeGraphHlslSyntaxHighlighter::FComputeGraphHlslSyntaxHighlighter(TSharedPtr<ISyntaxTokenizer> InTokenizer,FSyntaxTextStyle const & InSyntaxTextStyle,FTextBlockStyle const & InBoundFunctionStyle)
```

[Разбор связанной реализации](symbols-0603.md#sym-602018)

Комментарий исходника

```
Private constructor. Use Create().
```

<a id="sym-601914"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 33 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnComputeGraphItemSelected,EComputeGraphItemKind,int32,FName)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComputeGraphItemSelected,EComputeGraphItemKind,int32,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-601915"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 36 · prototype

```
DECLARE_DELEGATE_OneParam(FOnComputeGraphAddItem,EComputeGraphItemKind)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComputeGraphAddItem,EComputeGraphItemKind). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-601916"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 39 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnComputeGraphDeleteItem,EComputeGraphItemKind,int32)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComputeGraphDeleteItem,EComputeGraphItemKind,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-601917"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 42 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnComputeGraphDuplicateItem,EComputeGraphItemKind,int32)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComputeGraphDuplicateItem,EComputeGraphItemKind,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-601918"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 45 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnComputeGraphRenameItem,EComputeGraphItemKind,int32,FName)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComputeGraphRenameItem,EComputeGraphItemKind,int32,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-601919"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 48 · prototype

```
DECLARE_DELEGATE_OneParam(FOnComputeGraphKernelSelected,FName)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComputeGraphKernelSelected,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-601920"></a>

## SComputeGraphNavigator::SLATE_BEGIN_ARGS

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 58 · function

```
SComputeGraphNavigator::SLATE_BEGIN_ARGS(SComputeGraphNavigator)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-601921"></a>

## SComputeGraphNavigator::SLATE_ARGUMENT

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 59 · prototype

```
SComputeGraphNavigator::SLATE_ARGUMENT(UEditableComputeGraph *,Asset)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-601922"></a>

## SComputeGraphNavigator::Refresh

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 71 · prototype

```
void SComputeGraphNavigator::Refresh()
```

[Разбор связанной реализации](symbols-0603.md#sym-602033)

Комментарий исходника

```
Rebuild the tree from the current asset description and reapply selection/expansion.
```

<a id="sym-601923"></a>

## SComputeGraphNavigator::SetSelectedItem

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 74 · prototype

```
void SComputeGraphNavigator::SetSelectedItem(EComputeGraphItemKind Kind,int32 Index)
```

[Разбор связанной реализации](symbols-0603.md#sym-602034)

Комментарий исходника

```
Programmatically select an item (e.g. after Add or Duplicate). Pass INDEX_NONE to clear.
```

<a id="sym-601924"></a>

## SComputeGraphNavigator::RebuildItems

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 78 · prototype

```
void SComputeGraphNavigator::RebuildItems()
```

[Разбор связанной реализации](symbols-0603.md#sym-602035)

Комментарий исходника

```
Rebuilds RootItems from the current asset description.
```

<a id="sym-601925"></a>

## SComputeGraphNavigator::GenerateRow

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 80 · prototype

```
TSharedRef<ITableRow> SComputeGraphNavigator::GenerateRow(FNavigatorItemPtr Item,TSharedRef<STableViewBase> const & OwnerTable)
```

[Разбор связанной реализации](symbols-0603.md#sym-602036)

Комментарий исходника

```
Builds either a section header row or a leaf item row for the tree view.
```

<a id="sym-601926"></a>

## SComputeGraphNavigator::OnGetChildren

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 82 · prototype

```
void SComputeGraphNavigator::OnGetChildren(FNavigatorItemPtr Item,TArray<FNavigatorItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0603.md#sym-602037)

Комментарий исходника

```
Fills OutChildren from the item's Children array (header items only).
```

<a id="sym-601927"></a>

## SComputeGraphNavigator::BuildContextMenu

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 84 · prototype

```
TSharedPtr<SWidget> SComputeGraphNavigator::BuildContextMenu()
```

[Разбор связанной реализации](symbols-0603.md#sym-602038)

Комментарий исходника

```
Builds the right-click context menu for a selected leaf item.
```

<a id="sym-601928"></a>

## SComputeGraphNavigator::OnKeyDown

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 87 · prototype

```
FReply SComputeGraphNavigator::OnKeyDown(FGeometry const & MyGeometry,FKeyEvent const & InKeyEvent)
```

[Разбор связанной реализации](symbols-0603.md#sym-602046)

Комментарий исходника

```
Override key down handler to intercept F2 for inline rename on the selected item.
```

<a id="sym-601929"></a>

## SComputeGraphNavigator::OnSelectionChanged

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 90 · prototype

```
void SComputeGraphNavigator::OnSelectionChanged(FNavigatorItemPtr Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0603.md#sym-602039)

Комментарий исходника

```
Delegate functions.
```

<a id="sym-601930"></a>

## SComputeGraphNavigator::OnExpansionChanged

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 91 · prototype

```
void SComputeGraphNavigator::OnExpansionChanged(FNavigatorItemPtr Item,bool bExpanded)
```

[Разбор связанной реализации](symbols-0603.md#sym-602040)

<a id="sym-601931"></a>

## SComputeGraphNavigator::OnAddItemClicked

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 92 · prototype

```
void SComputeGraphNavigator::OnAddItemClicked(EComputeGraphItemKind Kind)
```

[Разбор связанной реализации](symbols-0603.md#sym-602041)

<a id="sym-601932"></a>

## SComputeGraphNavigator::OnRenameItemCommitted

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 93 · prototype

```
void SComputeGraphNavigator::OnRenameItemCommitted(EComputeGraphItemKind Kind,int32 Index,FName NewName)
```

[Разбор связанной реализации](symbols-0603.md#sym-602044)

<a id="sym-601933"></a>

## SComputeGraphNavigator::OnDeleteSelected

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 94 · prototype

```
void SComputeGraphNavigator::OnDeleteSelected()
```

[Разбор связанной реализации](symbols-0603.md#sym-602042)

<a id="sym-601934"></a>

## SComputeGraphNavigator::OnDuplicateSelected

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 95 · prototype

```
void SComputeGraphNavigator::OnDuplicateSelected()
```

[Разбор связанной реализации](symbols-0603.md#sym-602043)

<a id="sym-601935"></a>

## SComputeGraphNavigator::OnRenameSelected

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 96 · prototype

```
void SComputeGraphNavigator::OnRenameSelected()
```

[Разбор связанной реализации](symbols-0603.md#sym-602047)

<a id="sym-601936"></a>

## SComputeGraphNavigator::VerifyRenameText

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphNavigator.h, строка 99 · prototype

```
bool SComputeGraphNavigator::VerifyRenameText(FText const & NewText,FText & OutError,EComputeGraphItemKind Kind,int32 Index) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602045)

Комментарий исходника

```
Returns false and sets OutError if the candidate name is empty or already in use.
```

<a id="sym-601937"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphView.h, строка 9 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnComputeGraphNodeClicked,FName,bool)
```

Явное объявление · строки 9–9

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComputeGraphNodeClicked,FName,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-601938"></a>

## SComputeGraphView::SLATE_BEGIN_ARGS

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphView.h, строка 20 · function

```
SComputeGraphView::SLATE_BEGIN_ARGS(SComputeGraphView)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-601939"></a>

## SComputeGraphView::SLATE_ARGUMENT

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphView.h, строка 21 · prototype

```
SComputeGraphView::SLATE_ARGUMENT(UEditableComputeGraph *,Asset)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-601940"></a>

## SComputeGraphView::SetHighlightedKernel

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphView.h, строка 28 · prototype

```
void SComputeGraphView::SetHighlightedKernel(FName KernelName)
```

[Разбор связанной реализации](symbols-0603.md#sym-602049)

Комментарий исходника

```
Highlight edges connected to a specific kernel.
```

<a id="sym-601941"></a>

## SComputeGraphView::SetHighlightedInterface

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphView.h, строка 31 · prototype

```
void SComputeGraphView::SetHighlightedInterface(FName InterfaceName)
```

[Разбор связанной реализации](symbols-0603.md#sym-602050)

Комментарий исходника

```
Highlight a specific data interface node.
```

<a id="sym-601942"></a>

## SComputeGraphView::Refresh

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphView.h, строка 34 · prototype

```
void SComputeGraphView::Refresh()
```

[Разбор связанной реализации](symbols-0603.md#sym-602051)

Комментарий исходника

```
Rebuild the visual layout from the current asset description.
```

<a id="sym-601943"></a>

## SComputeGraphView::OnPaint

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphView.h, строка 38 · prototype

```
int32 SComputeGraphView::OnPaint(FPaintArgs const & Args,FGeometry const & AllottedGeometry,FSlateRect const & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,FWidgetStyle const & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602056)

Комментарий исходника

```
~ Begin SWidget interface.
```

<a id="sym-601944"></a>

## SComputeGraphView::ComputeDesiredSize

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphView.h, строка 39 · prototype

```
FVector2D SComputeGraphView::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602057)

<a id="sym-601945"></a>

## SComputeGraphView::OnMouseButtonDown

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphView.h, строка 40 · prototype

```
FReply SComputeGraphView::OnMouseButtonDown(FGeometry const & MyGeometry,FPointerEvent const & MouseEvent)
```

[Разбор связанной реализации](symbols-0603.md#sym-602058)

<a id="sym-601946"></a>

## SComputeGraphView::RebuildLayout

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/ComputeGraphView.h, строка 45 · prototype

```
void SComputeGraphView::RebuildLayout()
```

[Разбор связанной реализации](symbols-0603.md#sym-602052)

Комментарий исходника

```
Rebuilds NodeLayouts, Edges, centre lookup maps, and cached size metrics from the current asset description.
```

<a id="sym-601947"></a>

## UAssetDefinition_EditableComputeGraph::GetAssetDisplayName

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphAssetDefinition.h, строка 15 · prototype

```
FText UAssetDefinition_EditableComputeGraph::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602059)

Комментарий исходника

```
~ Begin UAssetDefinition Interface.
```

<a id="sym-601948"></a>

## UAssetDefinition_EditableComputeGraph::GetAssetColor

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphAssetDefinition.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_EditableComputeGraph::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602060)

<a id="sym-601949"></a>

## UAssetDefinition_EditableComputeGraph::GetAssetClass

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphAssetDefinition.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_EditableComputeGraph::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602061)

<a id="sym-601950"></a>

## UAssetDefinition_EditableComputeGraph::GetAssetCategories

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphAssetDefinition.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_EditableComputeGraph::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602062)

<a id="sym-601951"></a>

## UAssetDefinition_EditableComputeGraph::OpenAssets

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphAssetDefinition.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_EditableComputeGraph::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602063)

<a id="sym-601952"></a>

## FEditableComputeGraphDetailCustomization::MakeInstance

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphDetailCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FEditableComputeGraphDetailCustomization::MakeInstance(TSharedPtr<FComputeGraphEditorSelection> InSelection)
```

[Разбор связанной реализации](symbols-0603.md#sym-602064)

<a id="sym-601953"></a>

## FEditableComputeGraphDetailCustomization::CustomizeDetails

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphDetailCustomization.h, строка 20 · prototype

```
void FEditableComputeGraphDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0603.md#sym-602065)

Комментарий исходника

```
~ Begin IDetailCustomization Interface.
```

<a id="sym-601954"></a>

## FEditableComputeGraphEditorToolkit::Create

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 23 · prototype

```
TSharedRef<FEditableComputeGraphEditorToolkit> FEditableComputeGraphEditorToolkit::Create(UEditableComputeGraph * InAsset,EToolkitMode::Type InMode,TSharedPtr<IToolkitHost> InToolkitHost)
```

[Разбор связанной реализации](symbols-0603.md#sym-602078)

<a id="sym-601955"></a>

## FEditableComputeGraphEditorToolkit::GetAsset

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 26 · function

```
UEditableComputeGraph * FEditableComputeGraphEditorToolkit::GetAsset() const
```

AST · строки 26–26

```
26 Возвращает Asset
```

<a id="sym-601956"></a>

## FEditableComputeGraphEditorToolkit::CompileGraph

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 29 · prototype

```
void FEditableComputeGraphEditorToolkit::CompileGraph()
```

[Разбор связанной реализации](symbols-0603.md#sym-602118)

Комментарий исходника

```
Flushes any uncommitted HLSL text then triggers a full graph rebuild and shader compile.
```

<a id="sym-601957"></a>

## FEditableComputeGraphEditorToolkit::GetCompileState

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 33 · prototype

```
ECompileState FEditableComputeGraphEditorToolkit::GetCompileState() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602102)

Комментарий исходника

```
Inspects the graph description to determine the current compile state without recompiling.
```

<a id="sym-601958"></a>

## FEditableComputeGraphEditorToolkit::GetCompileStatusIcon

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 35 · prototype

```
FSlateIcon FEditableComputeGraphEditorToolkit::GetCompileStatusIcon() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602104)

Комментарий исходника

```
Returns the toolbar icon matching the current compile state.
```

<a id="sym-601959"></a>

## FEditableComputeGraphEditorToolkit::GetToolkitFName

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 39 · prototype

```
FName FEditableComputeGraphEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602081)

Комментарий исходника

```
~ Begin FAssetEditorToolkit Interface.
```

<a id="sym-601960"></a>

## FEditableComputeGraphEditorToolkit::GetBaseToolkitName

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 40 · prototype

```
FText FEditableComputeGraphEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602082)

<a id="sym-601961"></a>

## FEditableComputeGraphEditorToolkit::GetWorldCentricTabPrefix

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 41 · prototype

```
FString FEditableComputeGraphEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602083)

<a id="sym-601962"></a>

## FEditableComputeGraphEditorToolkit::GetWorldCentricTabColorScale

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 42 · prototype

```
FLinearColor FEditableComputeGraphEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602084)

<a id="sym-601963"></a>

## FEditableComputeGraphEditorToolkit::RegisterTabSpawners

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 43 · prototype

```
void FEditableComputeGraphEditorToolkit::RegisterTabSpawners(TSharedRef<FTabManager> const & InTabManager)
```

[Разбор связанной реализации](symbols-0603.md#sym-602087)

<a id="sym-601964"></a>

## FEditableComputeGraphEditorToolkit::UnregisterTabSpawners

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 44 · prototype

```
void FEditableComputeGraphEditorToolkit::UnregisterTabSpawners(TSharedRef<FTabManager> const & InTabManager)
```

[Разбор связанной реализации](symbols-0603.md#sym-602088)

<a id="sym-601965"></a>

## FEditableComputeGraphEditorToolkit::AddReferencedObjects

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 48 · prototype

```
void FEditableComputeGraphEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0603.md#sym-602085)

Комментарий исходника

```
~ Begin FGCObject Interface.
```

<a id="sym-601966"></a>

## FEditableComputeGraphEditorToolkit::GetReferencerName

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 49 · prototype

```
FString FEditableComputeGraphEditorToolkit::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602086)

<a id="sym-601967"></a>

## FEditableComputeGraphEditorToolkit::OnItemSelected

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 53 · prototype

```
void FEditableComputeGraphEditorToolkit::OnItemSelected(EComputeGraphItemKind Kind,int32 Index,FName Name)
```

[Разбор связанной реализации](symbols-0603.md#sym-602105)

Комментарий исходника

```
Updates the details panel and HLSL editor to reflect the newly selected item.
```

<a id="sym-601968"></a>

## FEditableComputeGraphEditorToolkit::OnAddItem

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 55 · prototype

```
void FEditableComputeGraphEditorToolkit::OnAddItem(EComputeGraphItemKind Kind)
```

[Разбор связанной реализации](symbols-0603.md#sym-602110)

Комментарий исходника

```
Appends a new kernel, interface, or binding object with a generated unique name.
```

<a id="sym-601969"></a>

## FEditableComputeGraphEditorToolkit::OnDeleteItem

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 57 · prototype

```
void FEditableComputeGraphEditorToolkit::OnDeleteItem(EComputeGraphItemKind Kind,int32 Index)
```

[Разбор связанной реализации](symbols-0603.md#sym-602111)

Комментарий исходника

```
Removes the item at Index and clears any dangling pin references to it.
```

<a id="sym-601970"></a>

## FEditableComputeGraphEditorToolkit::OnDuplicateItem

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 59 · prototype

```
void FEditableComputeGraphEditorToolkit::OnDuplicateItem(EComputeGraphItemKind Kind,int32 Index)
```

[Разбор связанной реализации](symbols-0603.md#sym-602112)

Комментарий исходника

```
Appends a deep copy of the item at Index with a "_Copy" suffix on its name.
```

<a id="sym-601971"></a>

## FEditableComputeGraphEditorToolkit::OnRenameItem

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 61 · prototype

```
void FEditableComputeGraphEditorToolkit::OnRenameItem(EComputeGraphItemKind Kind,int32 Index,FName NewName)
```

[Разбор связанной реализации](symbols-0603.md#sym-602113)

Комментарий исходника

```
Renames the item at Index and propagates the new name to any referencing pins.
```

<a id="sym-601972"></a>

## FEditableComputeGraphEditorToolkit::OnKernelSelected

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 63 · prototype

```
void FEditableComputeGraphEditorToolkit::OnKernelSelected(FName KernelName)
```

[Разбор связанной реализации](symbols-0603.md#sym-602108)

Комментарий исходника

```
Loads the selected kernel's source into the HLSL editor.
```

<a id="sym-601973"></a>

## FEditableComputeGraphEditorToolkit::OnHlslTextCommitted

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 65 · prototype

```
void FEditableComputeGraphEditorToolkit::OnHlslTextCommitted(FName KernelName,FString const & NewText)
```

[Разбор связанной реализации](symbols-0603.md#sym-602115)

Комментарий исходника

```
Syncs pin lists from the new HLSL text and marks the graph dirty.
```

<a id="sym-601974"></a>

## FEditableComputeGraphEditorToolkit::OnGraphNodeClicked

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 67 · prototype

```
void FEditableComputeGraphEditorToolkit::OnGraphNodeClicked(FName NodeName,bool bIsKernel)
```

[Разбор связанной реализации](symbols-0603.md#sym-602106)

Комментарий исходника

```
Selects the corresponding kernel or interface in the navigator when a graph node is clicked.
```

<a id="sym-601975"></a>

## FEditableComputeGraphEditorToolkit::OnCompileOutputChanged

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 69 · prototype

```
void FEditableComputeGraphEditorToolkit::OnCompileOutputChanged(TArray<FComputeKernelCompileMessage> const & NewMessages)
```

[Разбор связанной реализации](symbols-0603.md#sym-602096)

Комментарий исходника

```
Appends newly arrived compile messages to the output list view.
```

<a id="sym-601976"></a>

## FEditableComputeGraphEditorToolkit::OnOutputSelectionChanged

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 71 · prototype

```
void FEditableComputeGraphEditorToolkit::OnOutputSelectionChanged(TSharedPtr<FComputeKernelCompileMessage> Selected,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0603.md#sym-602097)

Комментарий исходника

```
Navigates the navigator to the kernel associated with the clicked output message.
```

<a id="sym-601977"></a>

## FEditableComputeGraphEditorToolkit::Init

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 75 · prototype

```
void FEditableComputeGraphEditorToolkit::Init(UEditableComputeGraph * InAsset,EToolkitMode::Type InMode,TSharedPtr<IToolkitHost> InToolkitHost)
```

[Разбор связанной реализации](symbols-0603.md#sym-602079)

Комментарий исходника

```
Initialises the toolkit: creates the layout, registers tab spawners, and binds all callbacks.
```

<a id="sym-601978"></a>

## FEditableComputeGraphEditorToolkit::SpawnTab_Navigator

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 78 · prototype

```
TSharedRef<SDockTab> FEditableComputeGraphEditorToolkit::SpawnTab_Navigator(FSpawnTabArgs const & Args)
```

[Разбор связанной реализации](symbols-0603.md#sym-602089)

Комментарий исходника

```
Tab spawn functions.
```

<a id="sym-601979"></a>

## FEditableComputeGraphEditorToolkit::SpawnTab_HlslEditor

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 79 · prototype

```
TSharedRef<SDockTab> FEditableComputeGraphEditorToolkit::SpawnTab_HlslEditor(FSpawnTabArgs const & Args)
```

[Разбор связанной реализации](symbols-0603.md#sym-602090)

<a id="sym-601980"></a>

## FEditableComputeGraphEditorToolkit::SpawnTab_GraphView

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 80 · prototype

```
TSharedRef<SDockTab> FEditableComputeGraphEditorToolkit::SpawnTab_GraphView(FSpawnTabArgs const & Args)
```

[Разбор связанной реализации](symbols-0603.md#sym-602092)

<a id="sym-601981"></a>

## FEditableComputeGraphEditorToolkit::SpawnTab_Details

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 81 · prototype

```
TSharedRef<SDockTab> FEditableComputeGraphEditorToolkit::SpawnTab_Details(FSpawnTabArgs const & Args)
```

[Разбор связанной реализации](symbols-0603.md#sym-602093)

<a id="sym-601982"></a>

## FEditableComputeGraphEditorToolkit::SpawnTab_Output

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 82 · prototype

```
TSharedRef<SDockTab> FEditableComputeGraphEditorToolkit::SpawnTab_Output(FSpawnTabArgs const & Args)
```

[Разбор связанной реализации](symbols-0603.md#sym-602094)

<a id="sym-601983"></a>

## FEditableComputeGraphEditorToolkit::GenerateOutputRow

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 85 · prototype

```
TSharedRef<ITableRow> FEditableComputeGraphEditorToolkit::GenerateOutputRow(TSharedPtr<FComputeKernelCompileMessage> Message,TSharedRef<STableViewBase> const & OwnerTable)
```

[Разбор связанной реализации](symbols-0603.md#sym-602095)

Комментарий исходника

```
Builds one row in the compile output list view.
```

<a id="sym-601984"></a>

## FEditableComputeGraphEditorToolkit::ExtendToolbar

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 88 · prototype

```
void FEditableComputeGraphEditorToolkit::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0603.md#sym-602099)

Комментарий исходника

```
Adds the compile button and status icon to the asset editor toolbar.
```

<a id="sym-601985"></a>

## FEditableComputeGraphEditorToolkit::RefreshHlslBoundFunctions

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 90 · prototype

```
void FEditableComputeGraphEditorToolkit::RefreshHlslBoundFunctions(FName KernelName)
```

[Разбор связанной реализации](symbols-0603.md#sym-602107)

Комментарий исходника

```
Pushes the current kernel's bound pin names into the HLSL editor for syntax highlighting.
```

<a id="sym-601986"></a>

## FEditableComputeGraphEditorToolkit::RefreshNavigatorAndDetails

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 92 · prototype

```
void FEditableComputeGraphEditorToolkit::RefreshNavigatorAndDetails()
```

[Разбор связанной реализации](symbols-0603.md#sym-602114)

Комментарий исходника

```
Marks the graph dirty, refreshes the navigator, graph view, and details panel.
```

<a id="sym-601987"></a>

## FEditableComputeGraphEditorToolkit::GenerateUniqueName

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphEditorToolkit.h, строка 95 · prototype

```
FName FEditableComputeGraphEditorToolkit::GenerateUniqueName(TArray<FName> const & Existing,FStringView Base)
```

[Разбор связанной реализации](symbols-0603.md#sym-602109)

Комментарий исходника

```
Unique name helper. Returns "Base", "Base1", "Base2" etc while avoiding names in Existing.
```

<a id="sym-601988"></a>

## UEditableComputeGraphFactory::UEditableComputeGraphFactory

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphFactory.h, строка 13 · prototype

```
UEditableComputeGraphFactory::UEditableComputeGraphFactory()
```

[Разбор связанной реализации](symbols-0603.md#sym-602119)

<a id="sym-601989"></a>

## UEditableComputeGraphFactory::FactoryCreateNew

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/EditableComputeGraphFactory.h, строка 16 · prototype

```
UObject * UEditableComputeGraphFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0603.md#sym-602120)

Комментарий исходника

```
~ Begin UFactory Interface.
```

<a id="sym-601990"></a>

## FHlslExternalPinParser::FindExternalPins

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/HlslExternalPinParser.h, строка 27 · prototype

```
TArray<FPinDeclaration> FHlslExternalPinParser::FindExternalPins(FStringView SourceText)
```

Комментарий исходника

```
Scan SourceText for DataInterface function calls.
The convention used by UEditableComputeGraph kernel authoring is that DataInterface function calls have the "DI_" prefix in the kernel.
These will be presented in the toolkit UI for binding.
The input/output direction is inferred from call-site context. If DI_*() is a standalone statement (only whitespace precedes it on the same line) then
the call discards its return value and we make the assumption it is an output pin.
```

<a id="sym-601991"></a>

## FHlslExternalPinParser::FindFunctionDefinitions

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/HlslExternalPinParser.h, строка 34 · prototype

```
TArray<FString> FHlslExternalPinParser::FindFunctionDefinitions(FStringView SourceText)
```

[Разбор связанной реализации](symbols-0603.md#sym-602123)

Комментарий исходника

```
Scan SourceText for top level function definitions. These are signatures followed by a body.
We returns the bare function names in declaration order.
This is usful for finding potential kernel EntryPoints.
```

<a id="sym-601992"></a>

## FHlslExternalPinParser::FunctionExistsInText

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/HlslExternalPinParser.h, строка 39 · prototype

```
bool FHlslExternalPinParser::FunctionExistsInText(FStringView SourceText,FString const & FunctionName)
```

[Разбор связанной реализации](symbols-0603.md#sym-602125)

Комментарий исходника

```
Returns true if FunctionName appears in SourceText as a whole-word identifier followed by '('.
```

<a id="sym-601993"></a>

## FKernelPinCustomization::MakeInstance

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/KernelPinCustomization.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> FKernelPinCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0603.md#sym-602126)

<a id="sym-601994"></a>

## FKernelPinCustomization::CustomizeHeader

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/KernelPinCustomization.h, строка 21 · prototype

```
void FKernelPinCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0603.md#sym-602127)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization Interface.
```

<a id="sym-601995"></a>

## FKernelPinCustomization::CustomizeChildren

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/KernelPinCustomization.h, строка 22 · prototype

```
void FKernelPinCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0603.md#sym-602128)

<a id="sym-601996"></a>

## FKernelPinCustomization::RefreshKernelFunctionNameOptions

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/KernelPinCustomization.h, строка 27 · prototype

```
void FKernelPinCustomization::RefreshKernelFunctionNameOptions()
```

[Разбор связанной реализации](symbols-0603.md#sym-602132)

Комментарий исходника

```
Rebuilds the kernel function combo options from the owning kernel's HLSL source.
```

<a id="sym-601997"></a>

## FKernelPinCustomization::RefreshInterfaceNameOptions

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/KernelPinCustomization.h, строка 29 · prototype

```
void FKernelPinCustomization::RefreshInterfaceNameOptions()
```

[Разбор связанной реализации](symbols-0603.md#sym-602133)

Комментарий исходника

```
Rebuilds the data interface combo options from the graph's interface list.
```

<a id="sym-601998"></a>

## FKernelPinCustomization::RefreshFunctionNameOptions

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/KernelPinCustomization.h, строка 31 · prototype

```
void FKernelPinCustomization::RefreshFunctionNameOptions()
```

[Разбор связанной реализации](symbols-0603.md#sym-602134)

Комментарий исходника

```
Rebuilds the DI function combo options from the currently selected interface's declared functions.
```

<a id="sym-601999"></a>

## FKernelPinCustomization::NeedsAttention

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/KernelPinCustomization.h, строка 34 · prototype

```
bool FKernelPinCustomization::NeedsAttention() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602140)

Комментарий исходника

```
Returns true when the pin is orphaned or any required field is unset.
```

<a id="sym-602000"></a>

## FKernelPinCustomization::GetHeaderSummaryText

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/KernelPinCustomization.h, строка 36 · prototype

```
FText FKernelPinCustomization::GetHeaderSummaryText() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602141)

Комментарий исходника

```
Text shown in the collapsed header row: "KernelFn → Interface::DIFn".
```

