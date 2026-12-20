# PythonScriptPlugin

[Все модули](README.md)

## `` EditorPythonScriptingLibrary:GetKeepPythonScriptAlive ``

Возвращает значение флага bKeepPythonScriptAlive.

Если false (по умолчанию), редактор будет закрыт при следующем такте (при реализации сценария Python в среде редактора с использованием инструмента командной строки UnrealEditor-Cmd).
Если true, редактор сам не закроется, и вам придётся закрыть его вручную, либо посредством установки значения false ещё раз, либо посредством вызова функции, например unreal.SystemLibrary.quit_editor().

@return Возвращает текущее значение флага bKeepPythonScriptAlive.

Результат — `` bool ``.

Категория — Editor Scripting | Python.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/PythonScriptPlugin.EditorPythonScriptingLibrary:GetKeepPythonScriptAlive ``

## `` EditorPythonScriptingLibrary:SetKeepPythonScriptAlive ``

Устанавливает флаг bKeepPythonScriptAlive.

Если false (по умолчанию), редактор будет закрыт при следующем такте (при реализации сценария Python в среде редактора с использованием инструмента командной строки UnrealEditor-Cmd).
Если true, редактор сам не закроется, и вам придётся закрыть его вручную, либо посредством установки значения false ещё раз, либо посредством вызова функции, например unreal.SystemLibrary.quit_editor().

@param bNewKeepAlive Новое значение флага bKeepPythonScriptAlive.
@return Возвращает результат решения пользователя, true=Ok, false=Отмена, либо false при работе в автоматическом режиме.

Результат — `` void ``.

Категория — Editor Scripting | Python.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bNewKeepAlive `` | `` bool `` | const | — |

`` /Script/PythonScriptPlugin.EditorPythonScriptingLibrary:SetKeepPythonScriptAlive ``

## `` PyTestChildInterface:FuncInterfaceChild ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Python|Internal.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` int32 `` | const | — |

`` /Script/PythonScriptPlugin.PyTestChildInterface:FuncInterfaceChild ``

## `` PyTestDelegate__DelegateSignature ``

Delegate to allow testing of the various script delegate features that are exposed to Python wrapped types.

Результат — `` int32 ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` int32 `` | — | — |

`` /Script/PythonScriptPlugin.PyTestDelegate__DelegateSignature ``

## `` PyTestInterface:FuncInterface ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Python|Internal.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` int32 `` | const | — |

`` /Script/PythonScriptPlugin.PyTestInterface:FuncInterface ``

## `` PyTestMulticastDelegate__DelegateSignature ``

Multicast delegate to allow testing of the various script delegate features that are exposed to Python wrapped types.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStr `` | `` FString `` | — | — |

`` /Script/PythonScriptPlugin.PyTestMulticastDelegate__DelegateSignature ``

## `` PyTestObject:CallFuncBlueprintImplementable ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` int32 `` | const | — |

`` /Script/PythonScriptPlugin.PyTestObject:CallFuncBlueprintImplementable ``

## `` PyTestObject:CallFuncBlueprintImplementablePackedGetter ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutValue `` | `` int32 `` | out | — |

`` /Script/PythonScriptPlugin.PyTestObject:CallFuncBlueprintImplementablePackedGetter ``

## `` PyTestObject:CallFuncBlueprintNative ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` int32 `` | const | — |

`` /Script/PythonScriptPlugin.PyTestObject:CallFuncBlueprintNative ``

## `` PyTestObject:CallFuncBlueprintNativeRef ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOutStruct `` | `` FPyTestStruct `` | out, reference | — |

`` /Script/PythonScriptPlugin.PyTestObject:CallFuncBlueprintNativeRef ``

## `` PyTestObject:DelegatePropertyCallback ``

UHT не удалось проанализировать значение по умолчанию для FieldPath.

Результат — `` int32 ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` int32 `` | const | — |

`` /Script/PythonScriptPlugin.PyTestObject:DelegatePropertyCallback ``

## `` PyTestObject:EmitScriptError ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/PythonScriptPlugin.PyTestObject:EmitScriptError ``

## `` PyTestObject:EmitScriptWarning ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/PythonScriptPlugin.PyTestObject:EmitScriptWarning ``

## `` PyTestObject:FuncBlueprintImplementable ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Python|Internal.

Флаги — Event, Public, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` int32 `` | const | — |

`` /Script/PythonScriptPlugin.PyTestObject:FuncBlueprintImplementable ``

## `` PyTestObject:FuncBlueprintImplementablePackedGetter ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Python|Internal.

Флаги — Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutValue `` | `` int32 `` | out | — |

`` /Script/PythonScriptPlugin.PyTestObject:FuncBlueprintImplementablePackedGetter ``

## `` PyTestObject:FuncBlueprintNative ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Python|Internal.

Флаги — Native, Event, Public, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` int32 `` | const | — |

`` /Script/PythonScriptPlugin.PyTestObject:FuncBlueprintNative ``

## `` PyTestObject:FuncBlueprintNativeRef ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Python|Internal.

Флаги — Native, Event, Public, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOutStruct `` | `` FPyTestStruct `` | out, reference | — |

`` /Script/PythonScriptPlugin.PyTestObject:FuncBlueprintNativeRef ``

## `` PyTestObject:FuncTakingFieldPath ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFieldPath `` | `` TFieldPath<FProperty> `` | out, reference, const | — |

`` /Script/PythonScriptPlugin.PyTestObject:FuncTakingFieldPath ``

## `` PyTestObject:FuncTakingPyTestChildStruct ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStruct `` | `` FPyTestChildStruct `` | out, reference, const | — |

`` /Script/PythonScriptPlugin.PyTestObject:FuncTakingPyTestChildStruct ``

## `` PyTestObject:FuncTakingPyTestDelegate ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDelegate `` | `` FPyTestDelegate `` | out, reference, const | — |
| `` InValue `` | `` int32 `` | const | — |

`` /Script/PythonScriptPlugin.PyTestObject:FuncTakingPyTestDelegate ``

## `` PyTestObject:FuncTakingPyTestStruct ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStruct `` | `` FPyTestStruct `` | out, reference, const | — |

`` /Script/PythonScriptPlugin.PyTestObject:FuncTakingPyTestStruct ``

## `` PyTestObject:FuncTakingPyTestStructDefault ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStruct `` | `` FPyTestStruct `` | out, reference, const | `` () `` |

`` /Script/PythonScriptPlugin.PyTestObject:FuncTakingPyTestStructDefault ``

## `` PyTestObject:GetConstantValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/PythonScriptPlugin.PyTestObject:GetConstantValue ``

## `` PyTestObject:LegacyFuncTakingPyTestStruct ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStruct `` | `` FPyTestStruct `` | out, reference, const | — |

`` /Script/PythonScriptPlugin.PyTestObject:LegacyFuncTakingPyTestStruct ``

## `` PyTestObject:MulticastDelegatePropertyCallback ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStr `` | `` FString `` | — | — |

`` /Script/PythonScriptPlugin.PyTestObject:MulticastDelegatePropertyCallback ``

## `` PyTestObject:ReturnArray ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<int32> ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/PythonScriptPlugin.PyTestObject:ReturnArray ``

## `` PyTestObject:ReturnFieldPath ``

В метаданных движка назначение этой функции не описано.

Результат — `` TFieldPath<FProperty> ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/PythonScriptPlugin.PyTestObject:ReturnFieldPath ``

## `` PyTestObject:ReturnMap ``

В метаданных движка назначение этой функции не описано.

Результат — `` TMap<int32,bool> ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/PythonScriptPlugin.PyTestObject:ReturnMap ``

## `` PyTestObject:ReturnSet ``

В метаданных движка назначение этой функции не описано.

Результат — `` TSet<int32> ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/PythonScriptPlugin.PyTestObject:ReturnSet ``

## `` PyTestObjectLibrary:GetOtherConstantValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Private, BlueprintCallable, BlueprintPure.

`` /Script/PythonScriptPlugin.PyTestObjectLibrary:GetOtherConstantValue ``

## `` PyTestObjectLibrary:IsBoolSet ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Private, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InObj `` | `` UPyTestObject* `` | const | — |

`` /Script/PythonScriptPlugin.PyTestObjectLibrary:IsBoolSet ``

## `` PyTestOtherInterface:FuncInterfaceOther ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Python|Internal.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` int32 `` | const | — |

`` /Script/PythonScriptPlugin.PyTestOtherInterface:FuncInterfaceOther ``

## `` PyTestSlateTickDelegate__DelegateSignature ``

Delegate for slate pre/post tick event.

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDeltaTime `` | `` float `` | — | — |

`` /Script/PythonScriptPlugin.PyTestSlateTickDelegate__DelegateSignature ``

## `` PyTestStructDelegate:OnNameCollisionDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PyStruct `` | `` FPyTestStruct `` | out, reference, const | — |

`` /Script/PythonScriptPlugin.PyTestStructDelegate:OnNameCollisionDelegate__DelegateSignature ``

## `` PyTestStructLibrary:AddFloat ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPyTestStruct ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStruct `` | `` FPyTestStruct `` | out, reference, const | — |
| `` InValue `` | `` float `` | const | — |

`` /Script/PythonScriptPlugin.PyTestStructLibrary:AddFloat ``

## `` PyTestStructLibrary:AddInt ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPyTestStruct ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStruct `` | `` FPyTestStruct `` | out, reference, const | — |
| `` InValue `` | `` int32 `` | const | — |

`` /Script/PythonScriptPlugin.PyTestStructLibrary:AddInt ``

## `` PyTestStructLibrary:AddStr ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPyTestStruct ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStruct `` | `` FPyTestStruct `` | out, reference, const | — |
| `` InValue `` | `` FString `` | — | — |

`` /Script/PythonScriptPlugin.PyTestStructLibrary:AddStr ``

## `` PyTestStructLibrary:ClearBoolMutable ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStruct `` | `` FPyTestStruct `` | out, reference, const | — |

`` /Script/PythonScriptPlugin.PyTestStructLibrary:ClearBoolMutable ``

## `` PyTestStructLibrary:ClearBoolMutableViaRef ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStruct `` | `` FPyTestStruct `` | out, reference | — |

`` /Script/PythonScriptPlugin.PyTestStructLibrary:ClearBoolMutableViaRef ``

## `` PyTestStructLibrary:GetConstantValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Private, BlueprintCallable, BlueprintPure.

`` /Script/PythonScriptPlugin.PyTestStructLibrary:GetConstantValue ``

## `` PyTestStructLibrary:IsBoolSet ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStruct `` | `` FPyTestStruct `` | out, reference, const | — |

`` /Script/PythonScriptPlugin.PyTestStructLibrary:IsBoolSet ``

## `` PyTestStructLibrary:LegacyIsBoolSet ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStruct `` | `` FPyTestStruct `` | out, reference, const | — |

`` /Script/PythonScriptPlugin.PyTestStructLibrary:LegacyIsBoolSet ``

## `` PyTestStructLibrary:SetBoolMutable ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStruct `` | `` FPyTestStruct `` | out, reference, const | — |

`` /Script/PythonScriptPlugin.PyTestStructLibrary:SetBoolMutable ``

## `` PyTestStructLibrary:SetBoolMutableViaRef ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Private, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStruct `` | `` FPyTestStruct `` | out, reference | — |

`` /Script/PythonScriptPlugin.PyTestStructLibrary:SetBoolMutableViaRef ``

## `` PyTestTypeHint:CheckArrayTypeHints ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FText> ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Param1 `` | `` TArray<FString> `` | out, reference, const | — |
| `` Param2 `` | `` TArray<FName> `` | out, reference, const | — |
| `` Param3 `` | `` TArray<FText> `` | out, reference, const | — |
| `` Param4 `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/PythonScriptPlugin.PyTestTypeHint:CheckArrayTypeHints ``

## `` PyTestTypeHint:CheckBoolTypeHints ``

Проверить подсказанные методы при вводе кода.

Результат — `` bool ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bParam1 `` | `` bool `` | — | — |
| `` bParam2 `` | `` bool `` | — | `` true `` |
| `` bParam3 `` | `` bool `` | — | `` false `` |

`` /Script/PythonScriptPlugin.PyTestTypeHint:CheckBoolTypeHints ``

## `` PyTestTypeHint:CheckDelegateTypeHints ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPyTestDelegate ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Param1 `` | `` FPyTestDelegate `` | out, reference, const | — |

`` /Script/PythonScriptPlugin.PyTestTypeHint:CheckDelegateTypeHints ``

## `` PyTestTypeHint:CheckEnumTypeHints ``

В метаданных движка назначение этой функции не описано.

Результат — `` EPyTestEnum ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Param1 `` | `` EPyTestEnum `` | — | — |
| `` Param2 `` | `` EPyTestEnum `` | — | `` One `` |

`` /Script/PythonScriptPlugin.PyTestTypeHint:CheckEnumTypeHints ``

## `` PyTestTypeHint:CheckFieldPathTypeHints ``

В метаданных движка назначение этой функции не описано.

Результат — `` TFieldPath<FProperty> ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Param1 `` | `` TFieldPath<FProperty> `` | const | — |

`` /Script/PythonScriptPlugin.PyTestTypeHint:CheckFieldPathTypeHints ``

## `` PyTestTypeHint:CheckFloatTypeHints ``

В метаданных движка назначение этой функции не описано.

Результат — `` double ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Param1 `` | `` float `` | — | — |
| `` Param2 `` | `` double `` | — | — |
| `` Param3 `` | `` float `` | — | `` -3.300000 `` |
| `` Param4 `` | `` double `` | — | `` 4.400000 `` |

`` /Script/PythonScriptPlugin.PyTestTypeHint:CheckFloatTypeHints ``

## `` PyTestTypeHint:CheckIntegerTypeHints ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Param1 `` | `` uint8 `` | — | — |
| `` Param2 `` | `` int32 `` | — | `` 4 `` |
| `` Param3 `` | `` int64 `` | — | `` 5 `` |

`` /Script/PythonScriptPlugin.PyTestTypeHint:CheckIntegerTypeHints ``

## `` PyTestTypeHint:CheckMapTypeHints ``

В метаданных движка назначение этой функции не описано.

Результат — `` TMap<FString,UObject*> ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Param1 `` | `` TMap<int32,FString> `` | out, reference, const | — |
| `` Param2 `` | `` TMap<int32,FName> `` | out, reference, const | — |
| `` Param3 `` | `` TMap<int32,FText> `` | out, reference, const | — |
| `` Param4 `` | `` TMap<int32,UObject*> `` | out, reference, const | — |

`` /Script/PythonScriptPlugin.PyTestTypeHint:CheckMapTypeHints ``

## `` PyTestTypeHint:CheckNameTypeHints ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Param1 `` | `` FName `` | out, reference, const | — |
| `` Param2 `` | `` FName `` | out, reference, const | `` Hi `` |

`` /Script/PythonScriptPlugin.PyTestTypeHint:CheckNameTypeHints ``

## `` PyTestTypeHint:CheckObjectTypeHints ``

В метаданных движка назначение этой функции не описано.

Результат — `` UPyTestObject* ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Param1 `` | `` UPyTestObject* `` | const | — |
| `` Param4 `` | `` UPyTestObject* `` | const | `` None `` |

`` /Script/PythonScriptPlugin.PyTestTypeHint:CheckObjectTypeHints ``

## `` PyTestTypeHint:CheckSetTypeHints ``

В метаданных движка назначение этой функции не описано.

Результат — `` TSet<FName> ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Param1 `` | `` TSet<FString> `` | out, reference, const | — |
| `` Param2 `` | `` TSet<FName> `` | out, reference, const | — |
| `` Param3 `` | `` TSet<UObject*> `` | out, reference, const | — |

`` /Script/PythonScriptPlugin.PyTestTypeHint:CheckSetTypeHints ``

## `` PyTestTypeHint:CheckStaticFunction ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Param1 `` | `` bool `` | — | — |
| `` Param2 `` | `` int32 `` | — | — |
| `` Param3 `` | `` double `` | — | — |
| `` Param4 `` | `` FString `` | — | — |

`` /Script/PythonScriptPlugin.PyTestTypeHint:CheckStaticFunction ``

## `` PyTestTypeHint:CheckStringTypeHints ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Param1 `` | `` FString `` | — | — |
| `` Param2 `` | `` FString `` | — | `` Hi `` |

`` /Script/PythonScriptPlugin.PyTestTypeHint:CheckStringTypeHints ``

## `` PyTestTypeHint:CheckStructTypeHints ``

В метаданных движка назначение этой функции не описано.

Результат — `` FPyTestStruct ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Param1 `` | `` FPyTestStruct `` | out, reference, const | — |
| `` Param2 `` | `` FPyTestStruct `` | out, reference, const | `` () `` |

`` /Script/PythonScriptPlugin.PyTestTypeHint:CheckStructTypeHints ``

## `` PyTestTypeHint:CheckTextTypeHints ``

В метаданных движка назначение этой функции не описано.

Результат — `` FText ``.

Категория — Python|Internal.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Param1 `` | `` FText `` | out, reference, const | — |
| `` Param2 `` | `` FText `` | out, reference, const | `` INVTEXT("Hi") `` |

`` /Script/PythonScriptPlugin.PyTestTypeHint:CheckTextTypeHints ``

## `` PyTestTypeHint:CheckTupleReturnType ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOutString `` | `` FString `` | out, reference | — |

`` /Script/PythonScriptPlugin.PyTestTypeHint:CheckTupleReturnType ``

## `` PyTestTypeHint:GetIntConst ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/PythonScriptPlugin.PyTestTypeHint:GetIntConst ``

## `` PyTestTypeHint:GetStringConst ``

Проверить подсказанные постоянные при вводе кода

Результат — `` FString ``.

Категория — Python|Internal.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/PythonScriptPlugin.PyTestTypeHint:GetStringConst ``

## `` PyTestVectorDelegate:OnNameCollisionDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms, HasDefaults.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Vec `` | `` FVector2D `` | out, reference, const | — |

`` /Script/PythonScriptPlugin.PyTestVectorDelegate:OnNameCollisionDelegate__DelegateSignature ``

## `` PythonScriptLibrary:ExecutePythonCommand ``

Выполнить указанную команду Python.
@param PythonCommand Выполняемая команда. Это может быть код Python или файл (с необязательными аргументами), который вы хотели бы запустить.
@return "true", если команда выполнена успешно, "false", если были ошибки (в журнале выходных данных будут выведены ошибки).

Результат — `` bool ``.

Категория — Python|Execution.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PythonCommand `` | `` FString `` | — | — |

`` /Script/PythonScriptPlugin.PythonScriptLibrary:ExecutePythonCommand ``

## `` PythonScriptLibrary:ExecutePythonCommandEx ``

Выполнить указанную команду Python.
@param PythonCommand Выполняемая команда. Это может быть код Python или файл (с необязательными аргументами), который вы хотели бы запустить.
@param ExecutionMode Управляет режимом, используемым для выполнения команды.
@param FileExecutionScope Управляет областью, используемой при выполнении файлов Python.
@param CommandResult Результат выполнения команды. В случае успеха для режима EvaluateStatement это будет фактический результат выполнения команды, а во всех остальных случаях — None. В случае сбоя это будет информация об ошибке (обычно отслеживание исключения Python).
@param LogOutput Вывод журнала, полученный во время выполнения команды.
@return "true", если команда выполнена успешно, "false", если были ошибки (в журнале выходных данных будут выведены ошибки).

Результат — `` bool ``.

Категория — Python|Execution.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PythonCommand `` | `` FString `` | — | — |
| `` CommandResult `` | `` FString `` | out | — |
| `` LogOutput `` | `` TArray<FPythonLogOutputEntry> `` | out | — |
| `` ExecutionMode `` | `` EPythonCommandExecutionMode `` | const | `` ExecuteFile `` |
| `` FileExecutionScope `` | `` EPythonFileExecutionScope `` | const | `` Private `` |

`` /Script/PythonScriptPlugin.PythonScriptLibrary:ExecutePythonCommandEx ``

## `` PythonScriptLibrary:ExecutePythonScript ``

Выполнить сценарий Python с группировкой аргументов.
@param PythonScript Исполняемый код Python.
@param PythonInputs Вариативные названия входных аргументов (внутренние; устанавливаются при помощи UK2Node_ExecutePythonScript).
@param PythonInputs Вариативные названия выходных аргументов (внутренние; устанавливаются при помощи UK2Node_ExecutePythonScript).
@return "true", если команда выполнена успешно, "false", если были ошибки (в журнале выходных данных будут выведены ошибки).

Результат — `` bool ``.

Категория — Python|Execution.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PythonScript `` | `` FString `` | — | — |
| `` PythonInputs `` | `` TArray<FString> `` | out, reference, const | — |
| `` PythonOutputs `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/PythonScriptPlugin.PythonScriptLibrary:ExecutePythonScript ``

## `` PythonScriptLibrary:ForceEnablePythonAtRuntime ``

Включить и инициализировать Python независимо от настроек, управляющих его включённым состоянием по умолчанию.
@return Возвращает true, если запрошено включение Python. Использовать IsPythonInitialized, чтобы проверить его фактическую инициализацию.

Результат — `` bool ``.

Категория — Python|Execution.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/PythonScriptPlugin.PythonScriptLibrary:ForceEnablePythonAtRuntime ``

## `` PythonScriptLibrary:IsPythonAvailable ``

Проверить доступность поддержки Python в текущей среде.
@note Может возвращаться false, пока IsPythonConfigured не станет true.

Результат — `` bool ``.

Категория — Python|Execution.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/PythonScriptPlugin.PythonScriptLibrary:IsPythonAvailable ``

## `` PythonScriptLibrary:IsPythonConfigured ``

Проверить, настроен ли Python.
@note Python может быть настроен, но еще не инициализирован (@see IsPythonInitialized).

Результат — `` bool ``.

Категория — Python|Execution.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/PythonScriptPlugin.PythonScriptLibrary:IsPythonConfigured ``

## `` PythonScriptLibrary:IsPythonInitialized ``

Проверить, инициализирован ли Python и готов ли он к использованию.

Результат — `` bool ``.

Категория — Python|Execution.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/PythonScriptPlugin.PythonScriptLibrary:IsPythonInitialized ``

