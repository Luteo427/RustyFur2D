# TypedElementRuntime

[Все модули](README.md)

## `` TypedElementAssetDataInterface:GetAllReferencedAssetDatas ``

Возвращает любые данные ресурса для объектов контента, на которые ссылается дескриптор.
Если указанный дескриптор сам по себе содержит допустимые данные ресурса, его следует вернуть как последний элемент массива.

@returns Возвращает массив допустимых данных ресурса.

Результат — `` TArray<FAssetData> ``.

Категория — TypedElementInterfaces|AssetData.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |

`` /Script/TypedElementRuntime.TypedElementAssetDataInterface:GetAllReferencedAssetDatas ``

## `` TypedElementAssetDataInterface:GetAssetData ``

Возвращает данные ресурса для данного дескриптора, если он есть.

Результат — `` FAssetData ``.

Категория — TypedElementInterfaces|AssetData.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |

`` /Script/TypedElementRuntime.TypedElementAssetDataInterface:GetAssetData ``

## `` TypedElementHierarchyInterface:GetChildElements ``

Получить логические дочерние элементы этого элемента, если таковые имеются.
Пример: актор может вернуть свой компонент, или компонент ISM может вернуть экземпляры своей статичной сетки.

@note Прикрепляется к OutElementHandles.

Результат — `` void ``.

Категория — TypedElementInterfaces|Hierarchy.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` OutElementHandles `` | `` TArray<FScriptTypedElementHandle> `` | out | — |
| `` bAllowCreate `` | `` bool `` | const | `` true `` |

`` /Script/TypedElementRuntime.TypedElementHierarchyInterface:GetChildElements ``

## `` TypedElementHierarchyInterface:GetParentElement ``

Получить логический родительский элемент этого элемента, если таковой имеется.
Пример: компонент может вернуть свой актор, или экземпляр статичной сетки может вернуть свой компонент ISM.

Результат — `` FScriptTypedElementHandle ``.

Категория — TypedElementInterfaces|Hierarchy.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` bAllowCreate `` | `` bool `` | const | `` true `` |

`` /Script/TypedElementRuntime.TypedElementHierarchyInterface:GetParentElement ``

## `` TypedElementObjectInterface:GetObject ``

Получить экземпляр объекта, который представляет этот дескриптор, если он есть.

Результат — `` UObject* ``.

Категория — TypedElementInterfaces|Object.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |

`` /Script/TypedElementRuntime.TypedElementObjectInterface:GetObject ``

## `` TypedElementObjectInterface:GetObjectClass ``

Получает класс экземпляра объекта, который представляет этот дескриптор, если он есть.

Результат — `` UClass* ``.

Категория — TypedElementInterfaces|Object.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |

`` /Script/TypedElementRuntime.TypedElementObjectInterface:GetObjectClass ``

## `` TypedElementPrimitiveCustomDataInterface:SetCustomData ``

Задаёт все значения CustomData примитива

Результат — `` void ``.

Категория — TypedElementInterfaces|CustomData.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` CustomDataFloats `` | `` TArray<float> `` | out, reference, const | — |
| `` bMarkRenderStateDirty `` | `` bool `` | — | `` false `` |

`` /Script/TypedElementRuntime.TypedElementPrimitiveCustomDataInterface:SetCustomData ``

## `` TypedElementPrimitiveCustomDataInterface:SetCustomDataValue ``

Задаёт одиночное значение CustomData примитива

Результат — `` void ``.

Категория — TypedElementInterfaces|CustomData.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` CustomDataIndex `` | `` int32 `` | — | — |
| `` CustomDataValue `` | `` float `` | — | — |
| `` bMarkRenderStateDirty `` | `` bool `` | — | `` false `` |

`` /Script/TypedElementRuntime.TypedElementPrimitiveCustomDataInterface:SetCustomDataValue ``

## `` TypedElementSelectionInterface:AllowSelectionModifiers ``

Проверить, разрешены или нет модификаторы выбора (Ctrl или Shift) при выборе этого элемента.

Результат — `` bool ``.

Категория — TypedElementInterfaces|Selection.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` InSelectionSet `` | `` FScriptTypedElementListProxy `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionInterface:AllowSelectionModifiers ``

## `` TypedElementSelectionInterface:CanDeselectElement ``

Проверить, можно ли отменить выбор данного элемента.

Результат — `` bool ``.

Категория — TypedElementInterfaces|Selection.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` InSelectionOptions `` | `` FTypedElementSelectionOptions `` | out, reference, const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionInterface:CanDeselectElement ``

## `` TypedElementSelectionInterface:CanSelectElement ``

Проверить, можно ли выбрать данный элемент.

Результат — `` bool ``.

Категория — TypedElementInterfaces|Selection.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` InSelectionOptions `` | `` FTypedElementSelectionOptions `` | out, reference, const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionInterface:CanSelectElement ``

## `` TypedElementSelectionInterface:DeselectElement ``

Попробовать отменить выбор данного элемента.
@return Возвращает значение "true", если выбор был изменён, в противном случае "false".

Результат — `` bool ``.

Категория — TypedElementInterfaces|Selection.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` InSelectionSet `` | `` FScriptTypedElementListProxy `` | — | — |
| `` InSelectionOptions `` | `` FTypedElementSelectionOptions `` | out, reference, const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionInterface:DeselectElement ``

## `` TypedElementSelectionInterface:GetSelectionElement ``

При наличии элемента вернуть элемент, который должен фактически выполнять операцию выбора.

Результат — `` FScriptTypedElementHandle ``.

Категория — TypedElementInterfaces|Selection.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` InCurrentSelection `` | `` FScriptTypedElementListProxy `` | const | — |
| `` InSelectionMethod `` | `` ETypedElementSelectionMethod `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionInterface:GetSelectionElement ``

## `` TypedElementSelectionInterface:IsElementSelected ``

Проверить, считается ли данный элемент в данный момент выбранным.

Результат — `` bool ``.

Категория — TypedElementInterfaces|Selection.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` InSelectionSet `` | `` FScriptTypedElementListProxy `` | const | — |
| `` InSelectionOptions `` | `` FTypedElementIsSelectedOptions `` | out, reference, const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionInterface:IsElementSelected ``

## `` TypedElementSelectionInterface:SelectElement ``

Попробовать выбрать данный элемент.
@return Возвращает значение "true", если выбор был изменён, в противном случае "false".

Результат — `` bool ``.

Категория — TypedElementInterfaces|Selection.

Флаги — RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` InSelectionSet `` | `` FScriptTypedElementListProxy `` | — | — |
| `` InSelectionOptions `` | `` FTypedElementSelectionOptions `` | out, reference, const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionInterface:SelectElement ``

## `` TypedElementSelectionSet:AllowSelectionModifiers ``

Проверить, разрешены или нет модификаторы выбора (Ctrl или Shift) при выборе этого элемента.

Результат — `` bool ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:AllowSelectionModifiers ``

## `` TypedElementSelectionSet:CanDeselectElement ``

Проверить, можно ли отменить выбор данного элемента.

Результат — `` bool ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` InSelectionOptions `` | `` FTypedElementSelectionOptions `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:CanDeselectElement ``

## `` TypedElementSelectionSet:CanSelectElement ``

Проверить, можно ли выбрать данный элемент.

Результат — `` bool ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` InSelectionOptions `` | `` FTypedElementSelectionOptions `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:CanSelectElement ``

## `` TypedElementSelectionSet:ClearSelection ``

Отменить текущий выбор.
@return Возвращает значение "true", если выбор был изменён, в противном случае "false".

Результат — `` bool ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSelectionOptions `` | `` FTypedElementSelectionOptions `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:ClearSelection ``

## `` TypedElementSelectionSet:CountSelectedElements ``

Посчитать количество выбранных элементов. При желании можно отфильтровать элементы, которые реализуют указанный интерфейс.

Результат — `` int32 ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBaseInterfaceType `` | `` TSubclassOf<UInterface> `` | const | `` None `` |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:CountSelectedElements ``

## `` TypedElementSelectionSet:CountSelectedObjects ``

Подсчёт количества выбранных объектов.

Результат — `` int32 ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRequiredClass `` | `` UClass* `` | const | `` None `` |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:CountSelectedObjects ``

## `` TypedElementSelectionSet:DeselectElement ``

Попробовать отменить выбор данного элемента.
@return Возвращает значение "true", если выбор был изменён, в противном случае "false".

Результат — `` bool ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` InSelectionOptions `` | `` FTypedElementSelectionOptions `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:DeselectElement ``

## `` TypedElementSelectionSet:DeselectElements ``

Попробовать отменить выбор данных элементов.
@return Возвращает значение "true", если выбор был изменён, в противном случае "false".

Результат — `` bool ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandles `` | `` TArray<FScriptTypedElementHandle> `` | out, reference, const | — |
| `` InSelectionOptions `` | `` FTypedElementSelectionOptions `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:DeselectElements ``

## `` TypedElementSelectionSet:GetBottomSelectedObject ``

Получить последний выбранный объект указанного типа.

Результат — `` UObject* ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRequiredClass `` | `` UClass* `` | const | `` None `` |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:GetBottomSelectedObject ``

## `` TypedElementSelectionSet:GetCurrentSelectionState ``

Сериализирует текущий набор для выбора.
Вызывающий код отвечает за хранение любой информации о состоянии. Набор выбора можно вернуть в предыдущее состояние, используя RestoreSelectionState.

@returns текущее состояние набора выбора.

Результат — `` FTypedElementSelectionSetState ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TypedElementRuntime.TypedElementSelectionSet:GetCurrentSelectionState ``

## `` TypedElementSelectionSet:GetNumSelectedElements ``

Получить количество выбранных элементов.

Результат — `` int32 ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/TypedElementRuntime.TypedElementSelectionSet:GetNumSelectedElements ``

## `` TypedElementSelectionSet:GetSelectedObjects ``

Получить массив выбранных объектов из выбранных в данный момент элементов.

Результат — `` TArray<UObject*> ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRequiredClass `` | `` UClass* `` | const | `` None `` |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:GetSelectedObjects ``

## `` TypedElementSelectionSet:GetSelectionElement ``

При наличии элемента вернуть элемент, который должен фактически выполнять операцию выбора.

Результат — `` FScriptTypedElementHandle ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` InSelectionMethod `` | `` ETypedElementSelectionMethod `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:GetSelectionElement ``

## `` TypedElementSelectionSet:GetTopSelectedObject ``

Получить первый выбранный объект указанного типа.

Результат — `` UObject* ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRequiredClass `` | `` UClass* `` | const | `` None `` |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:GetTopSelectedObject ``

## `` TypedElementSelectionSet:HasSelectedElements ``

Проверить наличие выбранных элементов. При желании можно отфильтровать элементы, которые реализуют указанный интерфейс.

Результат — `` bool ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBaseInterfaceType `` | `` TSubclassOf<UInterface> `` | const | `` None `` |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:HasSelectedElements ``

## `` TypedElementSelectionSet:HasSelectedObjects ``

Проверить, имеются или нет выбранные объекты.

Результат — `` bool ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRequiredClass `` | `` UClass* `` | const | `` None `` |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:HasSelectedObjects ``

## `` TypedElementSelectionSet:IsElementSelected ``

Проверить, считается ли данный элемент в данный момент выбранным.

Результат — `` bool ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` InSelectionOptions `` | `` FTypedElementIsSelectedOptions `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:IsElementSelected ``

## `` TypedElementSelectionSet:K2_GetSelectedElementHandles ``

Получить дескриптор каждого выбранного элемента. При желании можно отфильтровать элементы, которые реализуют указанный интерфейс.

Результат — `` TArray<FScriptTypedElementHandle> ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBaseInterfaceType `` | `` TSubclassOf<UInterface> `` | const | `` None `` |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:K2_GetSelectedElementHandles ``

## `` TypedElementSelectionSet:OnChangeDynamic__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SelectionSet `` | `` UTypedElementSelectionSet* `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:OnChangeDynamic__DelegateSignature ``

## `` TypedElementSelectionSet:OnPreChangeDynamic__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SelectionSet `` | `` UTypedElementSelectionSet* `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:OnPreChangeDynamic__DelegateSignature ``

## `` TypedElementSelectionSet:RestoreSelectionState ``

Восстанавливает набор выделения из указанного состояния.
Вызывающий код отвечает за управление каким-либо состоянием отмены.

Результат — `` void ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSelectionState `` | `` FTypedElementSelectionSetState `` | out, reference, const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:RestoreSelectionState ``

## `` TypedElementSelectionSet:SelectElement ``

Попробовать выбрать данный элемент.
@return Возвращает значение "true", если выбор был изменён, в противном случае "false".

Результат — `` bool ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandle `` | `` FScriptTypedElementHandle `` | out, reference, const | — |
| `` InSelectionOptions `` | `` FTypedElementSelectionOptions `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:SelectElement ``

## `` TypedElementSelectionSet:SelectElements ``

Попробовать выбрать данные элементы.
@return Возвращает значение "true", если выбор был изменён, в противном случае "false".

Результат — `` bool ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandles `` | `` TArray<FScriptTypedElementHandle> `` | out, reference, const | — |
| `` InSelectionOptions `` | `` FTypedElementSelectionOptions `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:SelectElements ``

## `` TypedElementSelectionSet:SetSelection ``

Попробовать выбрать данные элементы.
@note Аналогично вызову ClearSelection, а затем SelectElements, но выполняется за одну операцию.
@return Возвращает значение true, если выбор был изменён, в противном случае false.

Результат — `` bool ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InElementHandles `` | `` TArray<FScriptTypedElementHandle> `` | out, reference, const | — |
| `` InSelectionOptions `` | `` FTypedElementSelectionOptions `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSet:SetSelection ``

## `` TypedElementSelectionSetLibrary:DeselectElementsFromList ``

Попробовать отменить выбор данных элементов.
@return Возвращает значение "true", если выбор был изменён, в противном случае "false".

Результат — `` bool ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SelectionSet `` | `` UTypedElementSelectionSet* `` | — | — |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | const | — |
| `` SelectionOptions `` | `` FTypedElementSelectionOptions `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSetLibrary:DeselectElementsFromList ``

## `` TypedElementSelectionSetLibrary:GetNormalizedElementList ``

Получить нормализованную версию указанного списка элементов, которую можно использовать для выполнения операций, например манипулирование графическим ориентиром, его удаление, копирование  и т. д.
Тем самым будут выполняться такие действия, как расширение групп, а также устранение любых родительских<->дочерних элементов, чтобы операции дублирования не осуществлялись одновременно на родительском и дочернем элементах.

Результат — `` FScriptTypedElementListProxy ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SelectionSet `` | `` UTypedElementSelectionSet* `` | — | — |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | const | — |
| `` NormalizationOptions `` | `` FTypedElementSelectionNormalizationOptions `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSetLibrary:GetNormalizedElementList ``

## `` TypedElementSelectionSetLibrary:GetNormalizedSelection ``

Получить нормализованную версию этого выделенного набора, которую можно использовать для выполнения операций, например манипулирование графическим ориентиром, его удаление, копирование и т. д.
Тем самым будут выполняться такие действия, как расширение групп, а также устранение любых родительских<->дочерних элементов, чтобы операции дублирования не осуществлялись одновременно на родительском и дочернем элементах.

Результат — `` FScriptTypedElementListProxy ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SelectionSet `` | `` UTypedElementSelectionSet* `` | — | — |
| `` NormalizationOptions `` | `` FTypedElementSelectionNormalizationOptions `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSetLibrary:GetNormalizedSelection ``

## `` TypedElementSelectionSetLibrary:SelectElementsFromList ``

Попробовать выбрать данные элементы.
@return Возвращает значение "true", если выбор был изменён, в противном случае "false".

Результат — `` bool ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SelectionSet `` | `` UTypedElementSelectionSet* `` | — | — |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | const | — |
| `` SelectionOptions `` | `` FTypedElementSelectionOptions `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSetLibrary:SelectElementsFromList ``

## `` TypedElementSelectionSetLibrary:SetSelectionFromList ``

Попробовать выбрать данные элементы.
@note Аналогично вызову ClearSelection, а затем SelectElements, но выполняется за одну операцию.
@return Возвращает значение true, если выбор был изменён, в противном случае false.

Результат — `` bool ``.

Категория — TypedElementFramework|Selection.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SelectionSet `` | `` UTypedElementSelectionSet* `` | — | — |
| `` ElementList `` | `` FScriptTypedElementListProxy `` | const | — |
| `` SelectionOptions `` | `` FTypedElementSelectionOptions `` | const | — |

`` /Script/TypedElementRuntime.TypedElementSelectionSetLibrary:SetSelectionFromList ``

