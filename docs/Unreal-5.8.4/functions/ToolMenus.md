# ToolMenus

[Все модули](README.md)

## `` ToolMenu:AddDynamicSectionScript ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SectionName `` | `` FName `` | const | — |
| `` Object `` | `` UToolMenuSectionDynamic* `` | — | — |

`` /Script/ToolMenus.ToolMenu:AddDynamicSectionScript ``

## `` ToolMenu:AddMenuEntry ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SectionName `` | `` FName `` | const | — |
| `` Args `` | `` FToolMenuEntry `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenu:AddMenuEntry ``

## `` ToolMenu:AddMenuEntryObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InObject `` | `` UToolMenuEntryScript* `` | — | — |

`` /Script/ToolMenus.ToolMenu:AddMenuEntryObject ``

## `` ToolMenu:AddSectionScript ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SectionName `` | `` FName `` | const | — |
| `` Label `` | `` FText `` | out, reference, const | — |
| `` InsertName `` | `` FName `` | const | `` None `` |
| `` InsertType `` | `` EToolMenuInsertType `` | const | `` Default `` |
| `` Alignment `` | `` EToolMenuSectionAlign `` | const | `` Default `` |

`` /Script/ToolMenus.ToolMenu:AddSectionScript ``

## `` ToolMenu:AddSubMenuScript ``

В метаданных движка назначение этой функции не описано.

Результат — `` UToolMenu* ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Owner `` | `` FName `` | const | — |
| `` SectionName `` | `` FName `` | const | — |
| `` Name `` | `` FName `` | const | — |
| `` Label `` | `` FText `` | out, reference, const | — |
| `` ToolTip `` | `` FText `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenu:AddSubMenuScript ``

## `` ToolMenu:InitMenu ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Owner `` | `` FToolMenuOwner `` | const | — |
| `` Name `` | `` FName `` | — | — |
| `` Parent `` | `` FName `` | — | `` None `` |
| `` Type `` | `` EMultiBoxType `` | — | `` Menu `` |

`` /Script/ToolMenus.ToolMenu:InitMenu ``

## `` ToolMenu:RemoveMenuEntryObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InObject `` | `` UToolMenuEntryScript* `` | — | — |

`` /Script/ToolMenus.ToolMenu:RemoveMenuEntryObject ``

## `` ToolMenuContextExtensions:DebugLogContextObjectClasses ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuContextExtensions:DebugLogContextObjectClasses ``

## `` ToolMenuContextExtensions:FindByClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` UObject* ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |
| `` InClass `` | `` TSubclassOf<UObject> `` | — | — |

`` /Script/ToolMenus.ToolMenuContextExtensions:FindByClass ``

## `` ToolMenuDynamicCanExecuteAction__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuDynamicCanExecuteAction__DelegateSignature ``

## `` ToolMenuDynamicExecuteAction__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuDynamicExecuteAction__DelegateSignature ``

## `` ToolMenuDynamicGetActionCheckState__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` ECheckBoxState ``.

Флаги — Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuDynamicGetActionCheckState__DelegateSignature ``

## `` ToolMenuDynamicIsActionButtonVisible__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuDynamicIsActionButtonVisible__DelegateSignature ``

## `` ToolMenuDynamicIsActionChecked__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuDynamicIsActionChecked__DelegateSignature ``

## `` ToolMenuEntryExtensions:BreakScriptSlateIcon ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FScriptSlateIcon `` | out, reference, const | — |
| `` StyleSetName `` | `` FName `` | out | — |
| `` StyleName `` | `` FName `` | out | — |
| `` SmallStyleName `` | `` FName `` | out | — |

`` /Script/ToolMenus.ToolMenuEntryExtensions:BreakScriptSlateIcon ``

## `` ToolMenuEntryExtensions:BreakStringCommand ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FToolMenuStringCommand `` | out, reference, const | — |
| `` Type `` | `` EToolMenuStringCommandType `` | out | — |
| `` CustomType `` | `` FName `` | out | — |
| `` String `` | `` FString `` | out | — |

`` /Script/ToolMenus.ToolMenuEntryExtensions:BreakStringCommand ``

## `` ToolMenuEntryExtensions:BreakToolMenuOwner ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` FToolMenuOwner `` | out, reference, const | — |
| `` Name `` | `` FName `` | out | — |

`` /Script/ToolMenus.ToolMenuEntryExtensions:BreakToolMenuOwner ``

## `` ToolMenuEntryExtensions:GetLabel ``

В метаданных движка назначение этой функции не описано.

Результат — `` FText ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Target `` | `` FToolMenuEntry `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuEntryExtensions:GetLabel ``

## `` ToolMenuEntryExtensions:GetToolTip ``

В метаданных движка назначение этой функции не описано.

Результат — `` FText ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Target `` | `` FToolMenuEntry `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuEntryExtensions:GetToolTip ``

## `` ToolMenuEntryExtensions:InitMenuEntry ``

В метаданных движка назначение этой функции не описано.

Результат — `` FToolMenuEntry ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOwner `` | `` FName `` | const | — |
| `` InName `` | `` FName `` | const | — |
| `` InLabel `` | `` FText `` | out, reference, const | — |
| `` InToolTip `` | `` FText `` | out, reference, const | — |
| `` CommandType `` | `` EToolMenuStringCommandType `` | const | — |
| `` CustomCommandType `` | `` FName `` | const | — |
| `` CommandString `` | `` FString `` | — | — |

`` /Script/ToolMenus.ToolMenuEntryExtensions:InitMenuEntry ``

## `` ToolMenuEntryExtensions:MakeScriptSlateIcon ``

В метаданных движка назначение этой функции не описано.

Результат — `` FScriptSlateIcon ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StyleSetName `` | `` FName `` | const | — |
| `` StyleName `` | `` FName `` | const | — |
| `` SmallStyleName `` | `` FName `` | const | `` None `` |

`` /Script/ToolMenus.ToolMenuEntryExtensions:MakeScriptSlateIcon ``

## `` ToolMenuEntryExtensions:MakeStringCommand ``

В метаданных движка назначение этой функции не описано.

Результат — `` FToolMenuStringCommand ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Type `` | `` EToolMenuStringCommandType `` | — | — |
| `` CustomType `` | `` FName `` | — | — |
| `` String `` | `` FString `` | — | — |

`` /Script/ToolMenus.ToolMenuEntryExtensions:MakeStringCommand ``

## `` ToolMenuEntryExtensions:MakeToolMenuOwner ``

В метаданных движка назначение этой функции не описано.

Результат — `` FToolMenuOwner ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | — | — |

`` /Script/ToolMenus.ToolMenuEntryExtensions:MakeToolMenuOwner ``

## `` ToolMenuEntryExtensions:SetIcon ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Target `` | `` FToolMenuEntry `` | out, reference | — |
| `` StyleSetName `` | `` FName `` | const | — |
| `` StyleName `` | `` FName `` | const | `` None `` |
| `` SmallStyleName `` | `` FName `` | const | `` None `` |

`` /Script/ToolMenus.ToolMenuEntryExtensions:SetIcon ``

## `` ToolMenuEntryExtensions:SetLabel ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Target `` | `` FToolMenuEntry `` | out, reference | — |
| `` Label `` | `` FText `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuEntryExtensions:SetLabel ``

## `` ToolMenuEntryExtensions:SetStringCommand ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Target `` | `` FToolMenuEntry `` | out, reference | — |
| `` Type `` | `` EToolMenuStringCommandType `` | const | — |
| `` CustomType `` | `` FName `` | const | — |
| `` String `` | `` FString `` | — | — |

`` /Script/ToolMenus.ToolMenuEntryExtensions:SetStringCommand ``

## `` ToolMenuEntryExtensions:SetToolTip ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Target `` | `` FToolMenuEntry `` | out, reference | — |
| `` ToolTip `` | `` FText `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuEntryExtensions:SetToolTip ``

## `` ToolMenuEntryScript:CanExecute ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Advanced.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuEntryScript:CanExecute ``

## `` ToolMenuEntryScript:ConstructMenuEntry ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Advanced.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Menu `` | `` UToolMenu* `` | — | — |
| `` SectionName `` | `` FName `` | const | — |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuEntryScript:ConstructMenuEntry ``

## `` ToolMenuEntryScript:Execute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Action.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuEntryScript:Execute ``

## `` ToolMenuEntryScript:GetCheckState ``

В метаданных движка назначение этой функции не описано.

Результат — `` ECheckBoxState ``.

Категория — Advanced.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuEntryScript:GetCheckState ``

## `` ToolMenuEntryScript:GetIcon ``

В метаданных движка назначение этой функции не описано.

Результат — `` FScriptSlateIcon ``.

Категория — Advanced.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuEntryScript:GetIcon ``

## `` ToolMenuEntryScript:GetLabel ``

В метаданных движка назначение этой функции не описано.

Результат — `` FText ``.

Категория — Advanced.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuEntryScript:GetLabel ``

## `` ToolMenuEntryScript:GetToolTip ``

В метаданных движка назначение этой функции не описано.

Результат — `` FText ``.

Категория — Advanced.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuEntryScript:GetToolTip ``

## `` ToolMenuEntryScript:InitEntry ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Advanced.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OwnerName `` | `` FName `` | const | — |
| `` Menu `` | `` FName `` | const | — |
| `` Section `` | `` FName `` | const | — |
| `` Name `` | `` FName `` | const | — |
| `` Label `` | `` FText `` | out, reference, const | — |
| `` ToolTip `` | `` FText `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuEntryScript:InitEntry ``

## `` ToolMenuEntryScript:IsVisible ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Advanced.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuEntryScript:IsVisible ``

## `` ToolMenuEntryScript:RegisterMenuEntry ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Advanced.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ToolMenus.ToolMenuEntryScript:RegisterMenuEntry ``

## `` ToolMenuEntryScript:ShowInToolbarTopLevel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Advanced.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuEntryScript:ShowInToolbarTopLevel ``

## `` ToolMenuEntryScript:UnregisterMenuEntry ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Advanced.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ToolMenus.ToolMenuEntryScript:UnregisterMenuEntry ``

## `` ToolMenuSectionDynamic:ConstructSections ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Menu `` | `` UToolMenu* `` | — | — |
| `` Context `` | `` FToolMenuContext `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuSectionDynamic:ConstructSections ``

## `` ToolMenuSectionExtensions:AddEntry ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` FToolMenuSection `` | out, reference | — |
| `` Args `` | `` FToolMenuEntry `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuSectionExtensions:AddEntry ``

## `` ToolMenuSectionExtensions:AddEntryObject ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` FToolMenuSection `` | out, reference | — |
| `` InObject `` | `` UToolMenuEntryScript* `` | — | — |

`` /Script/ToolMenus.ToolMenuSectionExtensions:AddEntryObject ``

## `` ToolMenuSectionExtensions:GetLabel ``

В метаданных движка назначение этой функции не описано.

Результат — `` FText ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` FToolMenuSection `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuSectionExtensions:GetLabel ``

## `` ToolMenuSectionExtensions:SetLabel ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` FToolMenuSection `` | out, reference | — |
| `` Label `` | `` FText `` | out, reference, const | — |

`` /Script/ToolMenus.ToolMenuSectionExtensions:SetLabel ``

## `` ToolMenus:AddMenuEntryObject ``

Регистрирует объект записи в меню из схемы/сценария

Результат — `` bool ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MenuEntryObject `` | `` UToolMenuEntryScript* `` | — | — |

`` /Script/ToolMenus.ToolMenus:AddMenuEntryObject ``

## `` ToolMenus:ExtendMenu ``

Раскрывает меню без регистрации меню или запроса прав владения им. Вызов допускается даже в том случае, если меню пока не существует.
@param       Name    Название меню, которое нужно раскрыть
@return      ToolMenu        Объект меню

Результат — `` UToolMenu* ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |

`` /Script/ToolMenus.ToolMenus:ExtendMenu ``

## `` ToolMenus:FindContext ``

Находит объект контекста данного класса, если он существует

Результат — `` UObject* ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InContext `` | `` FToolMenuContext `` | out, reference, const | — |
| `` InClass `` | `` UClass* `` | — | — |

`` /Script/ToolMenus.ToolMenus:FindContext ``

## `` ToolMenus:FindMenu ``

Находит существующее меню, которое было зарегистрировано или расширено.
@param       Name    Название меню для поиска.
@return      ToolMenu        Объект меню. Если не найдено, возвращается null.

Результат — `` UToolMenu* ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |

`` /Script/ToolMenus.ToolMenus:FindMenu ``

## `` ToolMenus:Get ``

В метаданных движка назначение этой функции не описано.

Результат — `` UToolMenus* ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/ToolMenus.ToolMenus:Get ``

## `` ToolMenus:IsMenuRegistered ``

Определяет, было ли уже зарегистрировано меню.
@param       Name    Название меню для поиска.
@return      bool    True, если меню уже зарегистрировано.

Результат — `` bool ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |

`` /Script/ToolMenus.ToolMenus:IsMenuRegistered ``

## `` ToolMenus:RefreshAllWidgets ``

Перестраивает все текущие созданные виджеты в следующем такте.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ToolMenus.ToolMenus:RefreshAllWidgets ``

## `` ToolMenus:RefreshMenuWidget ``

Перестраивает все виджеты, сформированные из определённого меню.

Результат — `` bool ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | const | — |

`` /Script/ToolMenus.ToolMenus:RefreshMenuWidget ``

## `` ToolMenus:RegisterMenu ``

Регистрирует меню по его названию
@param       Parent  Необязательное название меню, которое нужно разместить сверху.
@param       Type    Тип меню, который будет сгенерирован, например: ToolBar, VerticalToolBar, и т. д.
@param       bWarnIfAlreadyRegistered        Показать предупреждение, если уже зарегистрировано
@return      ToolMenu        Объект меню

Результат — `` UToolMenu* ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | — | — |
| `` Parent `` | `` FName `` | const | `` None `` |
| `` Type `` | `` EMultiBoxType `` | — | `` Menu `` |
| `` bWarnIfAlreadyRegistered `` | `` bool `` | — | `` true `` |

`` /Script/ToolMenus.ToolMenus:RegisterMenu ``

## `` ToolMenus:RemoveEntry ``

Удаляет запись меню из существующего меню и секции

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MenuName `` | `` FName `` | const | — |
| `` Section `` | `` FName `` | const | — |
| `` Name `` | `` FName `` | const | — |

`` /Script/ToolMenus.ToolMenus:RemoveEntry ``

## `` ToolMenus:RemoveMenu ``

Отменяет регистрацию меню по названию

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MenuName `` | `` FName `` | const | — |

`` /Script/ToolMenus.ToolMenus:RemoveMenu ``

## `` ToolMenus:RemoveMenuEntryObject ``

Отменяет регистрацию объекта записи меню из схемы/сценария

Результат — `` bool ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MenuEntryObject `` | `` UToolMenuEntryScript* `` | — | — |

`` /Script/ToolMenus.ToolMenus:RemoveMenuEntryObject ``

## `` ToolMenus:RemoveSection ``

Удаляет секцию из существующего меню

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MenuName `` | `` FName `` | const | — |
| `` Section `` | `` FName `` | const | — |

`` /Script/ToolMenus.ToolMenus:RemoveSection ``

## `` ToolMenus:SetSectionLabel ``

Устанавливает отображаемый текст метки секции.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MenuName `` | `` FName `` | const | — |
| `` SectionName `` | `` FName `` | const | — |
| `` Label `` | `` FText `` | const | — |

`` /Script/ToolMenus.ToolMenus:SetSectionLabel ``

## `` ToolMenus:SetSectionPosition ``

Определяет, где вставить секцию в меню при генерации относительно названий других секций.

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MenuName `` | `` FName `` | const | — |
| `` SectionName `` | `` FName `` | const | — |
| `` OtherSectionName `` | `` FName `` | const | — |
| `` PositionType `` | `` EToolMenuInsertType `` | const | — |

`` /Script/ToolMenus.ToolMenus:SetSectionPosition ``

## `` ToolMenus:UnregisterOwnerByName ``

Удаляет все записи, которые были зарегистрированы под определённым именем владельца

Результат — `` void ``.

Категория — Tool Menus.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOwnerName `` | `` FName `` | — | — |

`` /Script/ToolMenus.ToolMenus:UnregisterOwnerByName ``

