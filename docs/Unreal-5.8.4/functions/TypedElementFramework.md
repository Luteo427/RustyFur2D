# TypedElementFramework

[Все модули](README.md)

## `` TestTypedElementInterfaceA:GetDisplayName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FText ``.

Категория — TypedElementFramework|Testing.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |

`` /Script/TypedElementFramework.TestTypedElementInterfaceA:GetDisplayName ``

## `` TestTypedElementInterfaceA:SetDisplayName ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — TypedElementFramework|Testing.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` InNewName `` | `` FText `` | — | — |
| `` bNotify `` | `` bool `` | — | `` true `` |

`` /Script/TypedElementFramework.TestTypedElementInterfaceA:SetDisplayName ``

## `` TestTypedElementInterfaceB:MarkAsTested ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — TypedElementFramework|Testing.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |

`` /Script/TypedElementFramework.TestTypedElementInterfaceB:MarkAsTested ``

## `` TestTypedElementInterfaceC:GetIsTested ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — TypedElementFramework|Testing.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |

`` /Script/TypedElementFramework.TestTypedElementInterfaceC:GetIsTested ``

## `` TypedElementHandleLibrary:Equal ``

Равны ли эти два дескриптора?

Результат — `` bool ``.

Категория — TypedElementFramework|Handle.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LHS `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` RHS `` | `` FScriptTypedElementHandle `` | out, reference, const | — |

`` /Script/TypedElementFramework.TypedElementHandleLibrary:Equal ``

## `` TypedElementHandleLibrary:IsSet ``

Был ли инициализирован этот дескриптор в допустимый элемент?

Результат — `` bool ``.

Категория — TypedElementFramework|Handle.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |

`` /Script/TypedElementFramework.TypedElementHandleLibrary:IsSet ``

## `` TypedElementHandleLibrary:NotEqual ``

Эти два дескриптора не равны?

Результат — `` bool ``.

Категория — TypedElementFramework|Handle.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LHS `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` RHS `` | `` FScriptTypedElementHandle `` | out, reference, const | — |

`` /Script/TypedElementFramework.TypedElementHandleLibrary:NotEqual ``

## `` TypedElementHandleLibrary:Release ``

Отпустить этот дескриптор и вернуть его в пустое состояние.

Результат — `` void ``.

Категория — TypedElementFramework|Handle.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementHandle `` | `` FScriptTypedElementHandle `` | out, reference | — |

`` /Script/TypedElementFramework.TypedElementHandleLibrary:Release ``

## `` TypedElementListLibrary:Add ``

Добавить данный элемент в этот список элементов, если его ещё нет в списке.
@return True, если дескриптор элемента был добавлен, false, если он уже находится в списке.

Результат — `` bool ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | — | — |
| `` ElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:Add ``

## `` TypedElementListLibrary:Append ``

Добавить дескрипторы данного элемента в список элементов.

Результат — `` void ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | — | — |
| `` ElementHandles `` | `` TArray<FScriptTypedElementHandle> `` | out, reference, const | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:Append ``

## `` TypedElementListLibrary:AppendList ``

Прикрепить другой список элементов к этому списку элементов.

Результат — `` void ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | — | — |
| `` OtherElementList `` | `` FScriptTypedElementListProxy `` | const | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:AppendList ``

## `` TypedElementListLibrary:Clone ``

Клонировать этот экземпляр списка.
@note Копируются только элементы; никакие привязки не копируются!

Результат — `` FScriptTypedElementListProxy ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | const | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:Clone ``

## `` TypedElementListLibrary:Contains ``

Этот список элементов содержит запись для указанного дескриптора элементов?

Результат — `` bool ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | const | — |
| `` ElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:Contains ``

## `` TypedElementListLibrary:CountElements ``

Посчитать количество элементов в этом списке. При желании можно отфильтровать элементы, которые реализуют указанный интерфейс.

Результат — `` int32 ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | const | — |
| `` BaseInterfaceType `` | `` TSubclassOf<UInterface> `` | const | `` None `` |

`` /Script/TypedElementFramework.TypedElementListLibrary:CountElements ``

## `` TypedElementListLibrary:CountElementsOfType ``

Посчитать количество в этом списке элементов заданного типа.

Результат — `` int32 ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | const | — |
| `` ElementTypeName `` | `` FName `` | const | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:CountElementsOfType ``

## `` TypedElementListLibrary:CreateScriptElementList ``

Создать пустой список элементов, связанных с указанным реестром.

Результат — `` FScriptTypedElementListProxy ``.

Категория — TypedElementFramework|Registry.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Registry `` | `` UTypedElementRegistry* `` | — | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:CreateScriptElementList ``

## `` TypedElementListLibrary:Empty ``

Удалить все записи из этого списка элементов, потенциально оставляя место для указанного количества записей.

Результат — `` void ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | — | — |
| `` Slack `` | `` int32 `` | const | `` 0 `` |

`` /Script/TypedElementFramework.TypedElementListLibrary:Empty ``

## `` TypedElementListLibrary:GetElementHandleAt ``

Получить дескриптор элемента по указанному индексу.
@note Использовать IsValidIndex для проверки допустимости.

Результат — `` FScriptTypedElementHandle ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | const | — |
| `` Index `` | `` int32 `` | const | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:GetElementHandleAt ``

## `` TypedElementListLibrary:GetElementHandles ``

Получить дескриптор каждого элемента в этом списке. При желании можно отфильтровать элементы, которые реализуют указанный интерфейс.

Результат — `` TArray<FScriptTypedElementHandle> ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | const | — |
| `` BaseInterfaceType `` | `` TSubclassOf<UInterface> `` | const | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:GetElementHandles ``

## `` TypedElementListLibrary:GetElementInterface ``

Получить элемент интерфейса из данного дескриптора.

Результат — `` UObject* ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | const | — |
| `` ElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` BaseInterfaceType `` | `` TSubclassOf<UInterface> `` | const | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:GetElementInterface ``

## `` TypedElementListLibrary:HasElements ``

Проверить наличие элементов в этом списке. При желании можно отфильтровать элементы, которые реализуют указанный интерфейс.

Результат — `` bool ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | const | — |
| `` BaseInterfaceType `` | `` TSubclassOf<UInterface> `` | const | `` None `` |

`` /Script/TypedElementFramework.TypedElementListLibrary:HasElements ``

## `` TypedElementListLibrary:HasElementsOfType ``

Проверить наличие в этом списке элементов заданного типа.

Результат — `` bool ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | const | — |
| `` ElementTypeName `` | `` FName `` | const | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:HasElementsOfType ``

## `` TypedElementListLibrary:IsValidIndex ``

Является ли указанный индекс действительной записью в этом списке элементов?

Результат — `` bool ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | const | — |
| `` Index `` | `` int32 `` | const | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:IsValidIndex ``

## `` TypedElementListLibrary:Num ``

Получить количество записей в данном списке элементов.

Результат — `` int32 ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | const | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:Num ``

## `` TypedElementListLibrary:Remove ``

Удалить данный дескриптор элемента из этого списка элементов, если он находится в списке.
@return True, если дескриптор элемента был удалён, false, если его нет в списке.

Результат — `` bool ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | — | — |
| `` ElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:Remove ``

## `` TypedElementListLibrary:Reserve ``

Предварительно выделить достаточный объем памяти в этом списке элементов для сохранения указанного количества записей.

Результат — `` void ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | — | — |
| `` Size `` | `` int32 `` | const | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:Reserve ``

## `` TypedElementListLibrary:Reset ``

Удалить все записи из этого списка элементов, сохраняя существующие назначения.

Результат — `` void ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | — | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:Reset ``

## `` TypedElementListLibrary:Shrink ``

Сжать хранилище для этого списка элементов для предотвращения избыточности.

Результат — `` void ``.

Категория — TypedElementFramework|List.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | — | — |

`` /Script/TypedElementFramework.TypedElementListLibrary:Shrink ``

## `` TypedElementRegistry:GetElementInterface ``

Получить интерфейс элементов, поддерживаемый указанным дескриптором, или нулевое значение, если поддержка для такого интерфейса отсутствует или используется недопустимый дескриптор.

Результат — `` UObject* ``.

Категория — TypedElementFramework|Registry.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` InBaseInterfaceType `` | `` TSubclassOf<UInterface> `` | const | — |

`` /Script/TypedElementFramework.TypedElementRegistry:GetElementInterface ``

## `` TypedElementRegistry:GetInstance ``

Получить экземпляр одиночки реестра, используемого в большинстве случаев.

Результат — `` UTypedElementRegistry* ``.

Категория — TypedElementFramework|Registry.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/TypedElementFramework.TypedElementRegistry:GetInstance ``

