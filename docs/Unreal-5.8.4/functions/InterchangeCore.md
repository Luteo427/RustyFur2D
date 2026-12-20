# InterchangeCore

[Все модули](README.md)

## `` InterchangeBaseNode:AddBooleanAttribute ``

Добавить логический атрибут к этому узлу. Возвращает значение false, если этот атрибут не существует или его невозможно добавить.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |
| `` Value `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeBaseNode:AddBooleanAttribute ``

## `` InterchangeBaseNode:AddDoubleAttribute ``

Добавить двойной атрибут к этому узлу. Возвращает значение false, если этот атрибут не существует или его невозможно добавить.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |
| `` Value `` | `` double `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeBaseNode:AddDoubleAttribute ``

## `` InterchangeBaseNode:AddFloatAttribute ``

Добавить атрибут с плавающей запятой к этому узлу. Возвращает значение false, если этот атрибут не существует или его невозможно добавить.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |
| `` Value `` | `` float `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeBaseNode:AddFloatAttribute ``

## `` InterchangeBaseNode:AddGuidAttribute ``

Добавить атрибут ГУИД к этому узлу. Возвращает значение false, если этот атрибут не существует или его невозможно добавить.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |
| `` Value `` | `` FGuid `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeBaseNode:AddGuidAttribute ``

## `` InterchangeBaseNode:AddInt32Attribute ``

Добавить атрибут int32 к этому узлу. Возвращает значение false, если этот атрибут не существует или его невозможно добавить.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |
| `` Value `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeBaseNode:AddInt32Attribute ``

## `` InterchangeBaseNode:AddLinearColorAttribute ``

Добавить атрибут FLinearColor к этому узлу. Возвращает значение false, если этот атрибут не существует или его невозможно добавить.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |
| `` Value `` | `` FLinearColor `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeBaseNode:AddLinearColorAttribute ``

## `` InterchangeBaseNode:AddStringAttribute ``

Добавить атрибут строки к этому узлу. Возвращает значение false, если этот атрибут не существует или его невозможно добавить.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |
| `` Value `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNode:AddStringAttribute ``

## `` InterchangeBaseNode:AddTargetNodeUid ``

Добавить уникальный идентификатор узла ресурса, относящийся к этому объекту.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetUid `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNode:AddTargetNodeUid ``

## `` InterchangeBaseNode:AddVector2Attribute ``

Добавить атрибут Vector2 к этому узлу. Возвращает значение false, если этот атрибут не существует или его невозможно добавить.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |
| `` Value `` | `` FVector2f `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeBaseNode:AddVector2Attribute ``

## `` InterchangeBaseNode:GetAssetName ``

Необязательно. Любой узел, который может импортировать или экспортировать ресурс, должен задать желаемое название ресурса.
Возвращает GetDisplayLabel(), если атрибут не был задан.

Результат — `` FString ``.

Категория — Interchange | Node.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeBaseNode:GetAssetName ``

## `` InterchangeBaseNode:GetBooleanAttribute ``

Получить атрибут логического типа из этого узла. Возвращает значение false, если атрибут не существует.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |
| `` OutValue `` | `` bool `` | out | — |

`` /Script/InterchangeCore.InterchangeBaseNode:GetBooleanAttribute ``

## `` InterchangeBaseNode:GetDesiredChildIndex ``

Вернуть требуемый индекс. Если атрибут не существует, будет возвращено значение INDEX_NONE.
Контейнер узлов Interchange будет использовать это значение для переупорядочивания дочерних элементов, если указан атрибут.

Использовать функцию UInterchangeBaseNodeContainer::SetNodeDesiredChildIndex, чтобы установить дочерний индекс этого узла. Это обеспечит постоянную синхронизацию кэша контейнеров.

Результат — `` int32 ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeBaseNode:GetDesiredChildIndex ``

## `` InterchangeBaseNode:GetDisplayLabel ``

Возвращает метку экрана.

Результат — `` FString ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeBaseNode:GetDisplayLabel ``

## `` InterchangeBaseNode:GetDoubleAttribute ``

Получить атрибут (тип с плавающей запятой, двойная точность) из этого узла. Возвращает значение false, если атрибут не существует.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |
| `` OutValue `` | `` double `` | out | — |

`` /Script/InterchangeCore.InterchangeBaseNode:GetDoubleAttribute ``

## `` InterchangeBaseNode:GetFloatAttribute ``

Получить атрибут (тип с плавающей запятой) из этого узла. Возвращает значение false, если атрибут не существует.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |
| `` OutValue `` | `` float `` | out | — |

`` /Script/InterchangeCore.InterchangeBaseNode:GetFloatAttribute ``

## `` InterchangeBaseNode:GetGuidAttribute ``

Получить атрибут ГУИД из этого узла. Возвращает значение false, если атрибут не существует.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |
| `` OutValue `` | `` FGuid `` | out | — |

`` /Script/InterchangeCore.InterchangeBaseNode:GetGuidAttribute ``

## `` InterchangeBaseNode:GetIconName ``

Имя значка, используемое для получения кисти при отображении узла в любом интерфейсе.

Результат — `` FName ``.

Категория — Interchange | Node.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeBaseNode:GetIconName ``

## `` InterchangeBaseNode:GetInt32Attribute ``

Получить атрибут int32 из этого узла. Возвращает значение false, если атрибут не существует.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |
| `` OutValue `` | `` int32 `` | out | — |

`` /Script/InterchangeCore.InterchangeBaseNode:GetInt32Attribute ``

## `` InterchangeBaseNode:GetLinearColorAttribute ``

Получить атрибут FLinearColor из этого узла. Возвращает значение false, если атрибут не существует.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |
| `` OutValue `` | `` FLinearColor `` | out | — |

`` /Script/InterchangeCore.InterchangeBaseNode:GetLinearColorAttribute ``

## `` InterchangeBaseNode:GetNamespace ``

Пространство имён — это префикс, добавляемый при вызове GetUniqueId().
Если атрибут существует, пространство имён заполнится и вернётся значение true.
Если атрибут не существует, OutNamespace не затрагивается и вернётся значение false.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Namespace `` | `` FString `` | out | — |

`` /Script/InterchangeCore.InterchangeBaseNode:GetNamespace ``

## `` InterchangeBaseNode:GetNodeContainerType ``

Вернуть тип контейнера узла, определяющий цель узла (узел фабрики, перенесённый узел сцены или перенесённый узел ресурса).

Результат — `` EInterchangeNodeContainerType ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeBaseNode:GetNodeContainerType ``

## `` InterchangeBaseNode:GetParentUid ``

Вернуть уникальный идентификатор родительского элемента. Если атрибут не существует, возвращает InvalidNodeUid().

Использовать функцию UInterchangeBaseNodeContainer::SetNodeParentUid для создания родительской иерархии. Это обеспечит постоянную синхронизацию кэша контейнеров
Рекомендуется использовать SetupNode (который также инициализирует, добавляет в контейнер и настраивает родительскую иерархию).

Результат — `` FString ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeBaseNode:GetParentUid ``

## `` InterchangeBaseNode:GetStringAttribute ``

Получить атрибут строкового типа из данного узла. Возвращает значение false, если атрибут не существует.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |
| `` OutValue `` | `` FString `` | out | — |

`` /Script/InterchangeCore.InterchangeBaseNode:GetStringAttribute ``

## `` InterchangeBaseNode:GetTargetNodeCount ``

Получить количество целевых ресурсов, относящихся к этому объекту.

Результат — `` int32 ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeBaseNode:GetTargetNodeCount ``

## `` InterchangeBaseNode:GetTargetNodeUids ``

Получить целевые ресурсы, относящиеся к этому объекту.

Результат — `` void ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutTargetAssets `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeCore.InterchangeBaseNode:GetTargetNodeUids ``

## `` InterchangeBaseNode:GetTypeName ``

Вернуть название типа узла для класса. Используется при создании отчётов об ошибках.

Результат — `` FString ``.

Категория — Interchange | Node.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeBaseNode:GetTypeName ``

## `` InterchangeBaseNode:GetUniqueID ``

Вернуть уникальный идентификатор, переданный в конструкторе.

Результат — `` FString ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeBaseNode:GetUniqueID ``

## `` InterchangeBaseNode:GetVector2Attribute ``

Получить атрибут Vector2 от этого узла. Возвращает значение false, если атрибут не существует.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |
| `` OutValue `` | `` FVector2f `` | out | — |

`` /Script/InterchangeCore.InterchangeBaseNode:GetVector2Attribute ``

## `` InterchangeBaseNode:InitializeNode ``

Инициализировать базовые данные узла.
@param UniqueID — уникальный идентификатор этого узла.
@param DisplayLabel — название узла.
Если для узла при инициализации также будет задан родительский узел, лучше использовать метод SetupNode из UInterchangeBaseNodeContainer.

Результат — `` void ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UniqueID `` | `` FString `` | — | — |
| `` DisplayLabel `` | `` FString `` | — | — |
| `` NodeContainerType `` | `` EInterchangeNodeContainerType `` | const | — |

`` /Script/InterchangeCore.InterchangeBaseNode:InitializeNode ``

## `` InterchangeBaseNode:IsEnabled ``

Если true, узел импортируется или экспортируется. Если false, он отбрасывается.
Если узел отключён, возвращает значение false. Возвращает значение true, если атрибута нет, или если он включён.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeBaseNode:IsEnabled ``

## `` InterchangeBaseNode:RemoveAttribute ``

Удалить указанный атрибут из этого узла. Возвращает значение false, если удаление невозможно. Если атрибут не существует, возвращает значение true.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeAttributeKey `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNode:RemoveAttribute ``

## `` InterchangeBaseNode:RemoveTargetNodeUid ``

Удалить уникальный идентификатор узла ресурса, относящийся к этому объекту.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetUid `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNode:RemoveTargetNodeUid ``

## `` InterchangeBaseNode:SetAssetName ``

Задать название для импортированного ресурса, представляемого этим узлом. Фабрика ресурсов будет вызывать функцию GetAssetName().

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetName `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNode:SetAssetName ``

## `` InterchangeBaseNode:SetDisplayLabel ``

Изменить метку экрана.
@param InDisplayLabel — Требуемый текст отображаемой метки. Зачищается до значения "Null", если пусто или равно "Нет".

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDisplayLabel `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNode:SetDisplayLabel ``

## `` InterchangeBaseNode:SetEnabled ``

Определить необходимость включить этот узел в процесс импорта или экспорта.
@param bIsEnabled — Если true, узел импортируется или экспортируется. Если false, он отбрасывается.
@return Возвращает значение true, если атрибут установлен, иначе — false.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsEnabled `` | `` bool `` | const | — |

`` /Script/InterchangeCore.InterchangeBaseNode:SetEnabled ``

## `` InterchangeBaseNodeContainer:AddNode ``

Добавить узел в контейнер. Узел добавляется на карту TMap.

@param Node - Указатель на добавляемый узел
@return: Возвращает уникальный идентификатор узла добавленного элемента. Если узел уже существует, он вернёт существующий идентификатор. Вернуть InvalidNodeUid, если узел невозможно добавить.

Результат — `` FString ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` UInterchangeBaseNode* `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:AddNode ``

## `` InterchangeBaseNodeContainer:ClearNodeParentUid ``

Удалить ParentUid узла, превратив его в высокоуровневый узел

Результат — `` bool ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeUniqueID `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:ClearNodeParentUid ``

## `` InterchangeBaseNodeContainer:ComputeChildrenCache ``

Заполнить кэш дочерних уникальных идентификаторов для оптимизации вызова GetNodeChildrenUids.

Результат — `` void ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:ComputeChildrenCache ``

## `` InterchangeBaseNodeContainer:GetFactoryNode ``

Получить указатель узла фабрики.

Результат — `` UInterchangeFactoryBaseNode* ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeUniqueID `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:GetFactoryNode ``

## `` InterchangeBaseNodeContainer:GetIsAncestor ``

Проверяет, является или нет ParentNodeUID родительским.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeUniqueID `` | `` FString `` | — | — |
| `` AncestorUID `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:GetIsAncestor ``

## `` InterchangeBaseNodeContainer:GetNode ``

Получить указатель на узел. После добавления в контейнер узлы считаются константами.

Результат — `` UInterchangeBaseNode* ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeUniqueID `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:GetNode ``

## `` InterchangeBaseNodeContainer:GetNodeChildren ``

Получить дочерний элемент n const узла

Результат — `` UInterchangeBaseNode* ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeUniqueID `` | `` FString `` | — | — |
| `` ChildIndex `` | `` int32 `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:GetNodeChildren ``

## `` InterchangeBaseNodeContainer:GetNodeChildrenCount ``

Получить количество дочерних элементов узла.

Результат — `` int32 ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeUniqueID `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:GetNodeChildrenCount ``

## `` InterchangeBaseNodeContainer:GetNodeChildrenUids ``

Получить уникальные идентификаторы всех дочерних элементов узла.

Результат — `` TArray<FString> ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeUniqueID `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:GetNodeChildrenUids ``

## `` InterchangeBaseNodeContainer:GetNodes ``

Вернуть все узлы типа ClassNode.

Результат — `` void ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ClassNode `` | `` UClass* `` | const | — |
| `` OutNodes `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:GetNodes ``

## `` InterchangeBaseNodeContainer:GetRoots ``

Вернуть все узлы, не имеющие родительских элементов.

Результат — `` void ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RootNodes `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:GetRoots ``

## `` InterchangeBaseNodeContainer:IsNodeUidValid ``

Вернуть значение true, если в контейнере существует уникальный идентификатор узла.

Результат — `` bool ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeUniqueID `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:IsNodeUidValid ``

## `` InterchangeBaseNodeContainer:LoadFromFile ``

Выполнить сериализацию контейнера узла из указанного файла.

Результат — `` void ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Filename `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:LoadFromFile ``

## `` InterchangeBaseNodeContainer:RemoveFactoryNode ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeUniqueID `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:RemoveFactoryNode ``

## `` InterchangeBaseNodeContainer:RemoveNode ``

Удалить узел из карты узлов по его NodeUniqueID.

Результат — `` void ``.

Категория — Interchange | Node Container.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeUniqueID `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:RemoveNode ``

## `` InterchangeBaseNodeContainer:ReplaceFactoryNode ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeUniqueID `` | `` FString `` | — | — |
| `` NewNode `` | `` UInterchangeFactoryBaseNode* `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:ReplaceFactoryNode ``

## `` InterchangeBaseNodeContainer:Reset ``

Очистить контейнер

Результат — `` void ``.

Категория — Interchange | Node Container.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:Reset ``

## `` InterchangeBaseNodeContainer:ResetChildrenCache ``

Сбросить кэш дочерних уникальных идентификаторов.

Результат — `` void ``.

Категория — Interchange | Node Container.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:ResetChildrenCache ``

## `` InterchangeBaseNodeContainer:SaveToFile ``

Выполнить сериализацию контейнера узла в указанный файл.

Результат — `` void ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Filename `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:SaveToFile ``

## `` InterchangeBaseNodeContainer:SetNamespace ``

Задать пространство имён для всех узлов целевого класса в данном контейнере. Допустимое пространство имён узлов — это префикс уникального идентификатора в UInterchangeBaseNode::GetUniqueId().
После добавления пространства имён эта функция находит любой строковый атрибут во всех узлах, которые ссылаются на уникальный идентификатор узла, и заменяет значение атрибута новым уникальным идентификатором.
На последнем шаге контейнеру узлов переназначаются новые идентификаторы.

@Param Namespace - Новое пространство имён, которое требуется установить. Чтобы удалить существующее пространство имён, нужно передать пустую строку.
@Param TargetClass - Необязательный параметр, представляющий класс узла, к которому требуется применить пространство имён. Если передаётся null, то все узлы маркируются в соответствии с пространством имён

@Note - Изменение пространства имён всех узлов не сработает, поскольку некоторые классы узлов используют комбинацию уникальных
 идентификаторов в своих атрибутах и мы не можем изменить эти атрибуты общим способом.

Результат — `` void ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Namespace `` | `` FString `` | — | — |
| `` TargetClass `` | `` UClass* `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:SetNamespace ``

## `` InterchangeBaseNodeContainer:SetNodeDesiredChildIndex ``

Установите требуемый дочерний индекс узла.

Результат — `` bool ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeUniqueID `` | `` FString `` | — | — |
| `` NewNodeDesiredChildIndex `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:SetNodeDesiredChildIndex ``

## `` InterchangeBaseNodeContainer:SetNodeParentUid ``

Задать ParentUid узла.

Результат — `` bool ``.

Категория — Interchange | Node Container.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeUniqueID `` | `` FString `` | — | — |
| `` NewParentNodeUid `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeBaseNodeContainer:SetNodeParentUid ``

## `` InterchangeFactoryBase:GetFactoryAssetType ``

Вернуть тип ресурса, который может создать эта фабрика.

Результат — `` EInterchangeFactoryAssetType ``.

Категория — Interchange | Factory.

Флаги — Native, Public, BlueprintCallable.

`` /Script/InterchangeCore.InterchangeFactoryBase:GetFactoryAssetType ``

## `` InterchangeFactoryBase:GetFactoryClass ``

Вернуть объект UClass, который может создать эта фабрика.

Результат — `` UClass* ``.

Категория — Interchange | Factory.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeFactoryBase:GetFactoryClass ``

## `` InterchangeFactoryBase:GetSourceFilenames ``

Заполняет массив OutSourceFilenames списком исходных файлов, содержащихся в исходных данных ресурсов.
Возвращает значение true, если операция успешно выполнена.

Результат — `` bool ``.

Категория — Interchange | Factory.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | const | — |
| `` OutSourceFilenames `` | `` TArray<FString> `` | out | — |

`` /Script/InterchangeCore.InterchangeFactoryBase:GetSourceFilenames ``

## `` InterchangeFactoryBase:SetSourceFilename ``

Устанавливает источник объекта по указанному индексу в заданном SourceFileName.

Результат — `` bool ``.

Категория — Interchange | Factory.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | const | — |
| `` SourceFilename `` | `` FString `` | — | — |
| `` SourceIndex `` | `` int32 `` | — | — |

`` /Script/InterchangeCore.InterchangeFactoryBase:SetSourceFilename ``

## `` InterchangeFactoryBaseNode:AddFactoryDependencyUid ``

Добавить одну зависимость к этому объекту.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:AddFactoryDependencyUid ``

## `` InterchangeFactoryBaseNode:GetCustomLevelUid ``

Если этот узел представляет ресурс сцены (актор), возвратить конкретный уровень, на которому будет создан этот ресурс сцены.

Результат — `` bool ``.

Категория — Interchange | Node | ActorFactory.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:GetCustomLevelUid ``

## `` InterchangeFactoryBaseNode:GetCustomReferenceObject ``

Вернуть пользовательский ReferenceObject: UObject, созданный этим узлом фабрики.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FSoftObjectPath `` | out | — |

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:GetCustomReferenceObject ``

## `` InterchangeFactoryBaseNode:GetCustomSubPath ``

Вернуть пользовательский подпуть в PackageBasePath, где будут создаваться ресурсы.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | out | — |

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:GetCustomSubPath ``

## `` InterchangeFactoryBaseNode:GetFactoryDependencies ``

Получить зависимости для этого объекта.

Результат — `` TSet<FString> ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:GetFactoryDependencies ``

## `` InterchangeFactoryBaseNode:GetFactoryDependenciesCount ``

Получить количество зависимостей фабрики для данного объекта.

Результат — `` int32 ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:GetFactoryDependenciesCount ``

## `` InterchangeFactoryBaseNode:GetFactoryDependency ``

Получить одну зависимость для этого объекта.

Результат — `` void ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | const | — |
| `` OutDependency `` | `` FString `` | out | — |

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:GetFactoryDependency ``

## `` InterchangeFactoryBaseNode:GetObjectClass ``

Возвращает UClass представляемого объекта, чтобы можно было найти фабрику/средство записи.

Результат — `` UClass* ``.

Категория — Interchange | Node.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:GetObjectClass ``

## `` InterchangeFactoryBaseNode:GetReimportStrategyFlags ``

Вернуть флаги стратегии реимпорта.

Результат — `` EReimportStrategyFlags ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:GetReimportStrategyFlags ``

## `` InterchangeFactoryBaseNode:HasFactoryDependency ``

Возвращает значение true, если этот узел фабрики имеет зависимость от фабрики, Uid которой — DependencyUid.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:HasFactoryDependency ``

## `` InterchangeFactoryBaseNode:IsRuntimeImportAllowed ``

Возвращает значение, указывающее на возможность импорта класса в среде выполнения.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:IsRuntimeImportAllowed ``

## `` InterchangeFactoryBaseNode:RemoveFactoryDependencyUid ``

Удалить одну зависимость из этого объекта.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DependencyUid `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:RemoveFactoryDependencyUid ``

## `` InterchangeFactoryBaseNode:SetCustomLevelUid ``

Если этот узел представляет ресурс сцены (актор), вы можете задать уровень, на которому будет создан этот ресурс сцены.

Результат — `` bool ``.

Категория — Interchange | Node | ActorFactory.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:SetCustomLevelUid ``

## `` InterchangeFactoryBaseNode:SetCustomReferenceObject ``

Задать пользовательский ReferenceObject: UObject, созданный этим узлом фабрики.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FSoftObjectPath `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:SetCustomReferenceObject ``

## `` InterchangeFactoryBaseNode:SetCustomSubPath ``

Устанавливает пользовательский подпуть в PackageBasePath, где будут создаваться ресурсы.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:SetCustomSubPath ``

## `` InterchangeFactoryBaseNode:SetForceNodeReimport ``

Разрешить создание объекта Unreal, даже если он был ранее удалён в редакторе.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:SetForceNodeReimport ``

## `` InterchangeFactoryBaseNode:SetReimportStrategyFlags ``

Изменить флаги стратегии реимпорта.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ReimportStrategyFlags `` | `` EReimportStrategyFlags `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:SetReimportStrategyFlags ``

## `` InterchangeFactoryBaseNode:SetSkipNodeImport ``

Добавить атрибут пропуска узла. Использовать эту функцию для отмены создания ресурса Unreal. См. дополнительную документацию в ShouldSkipNodeImport.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:SetSkipNodeImport ``

## `` InterchangeFactoryBaseNode:ShouldForceNodeReimport ``

Вернуть значение, указывающее на то, следует или нет создавать этот объект, даже если он был удалён в редакторе.
Вернуть значение false по умолчанию.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:ShouldForceNodeReimport ``

## `` InterchangeFactoryBaseNode:ShouldSkipNodeImport ``

Вернуть значение true, если этот узел должен пропустить процесс импорта фабрики; в противном случае — false.
Узлы могут оказаться в ситуации, когда требуется пропустить процесс импорта, потому что связанный ресурс нельзя импортировать по множеству причин. Например:
- Ресурс уже существует и представляет другой тип (UClass).
- Ресурс уже существует и сейчас компилируется.
- Ресурс уже существует и импортируется другим параллельной задачей импорта (например, пользователь импортирует несколько файлов одновременно в одну и ту же папку с контентом).

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:ShouldSkipNodeImport ``

## `` InterchangeFactoryBaseNode:UnsetForceNodeReimport ``

Запретить создание объекта Unreal, если он был ранее удалён в редакторе.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:UnsetForceNodeReimport ``

## `` InterchangeFactoryBaseNode:UnsetSkipNodeImport ``

Удалить атрибут пропуска узла. См. дополнительную документацию в ShouldSkipNodeImport.

Результат — `` bool ``.

Категория — Interchange | Node.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/InterchangeCore.InterchangeFactoryBaseNode:UnsetSkipNodeImport ``

## `` InterchangePipelineBase:DoesPropertyStatesExist ``

Вернуть значение true, если свойство имеет действительные состояния, или false, если состояния для свойства не заданы.

Результат — `` bool ``.

Категория — Interchange | Pipeline.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PropertyPath `` | `` FName `` | const | — |

`` /Script/InterchangeCore.InterchangePipelineBase:DoesPropertyStatesExist ``

## `` InterchangePipelineBase:FindOrAddPropertyStates ``

Вернуть ссылку на изменяемые состояния свойства. Добавить состояния свойств, если они не существуют.

Результат — `` FInterchangePipelinePropertyStates ``.

Категория — Interchange | Pipeline.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PropertyPath `` | `` FName `` | const | — |

`` /Script/InterchangeCore.InterchangePipelineBase:FindOrAddPropertyStates ``

## `` InterchangePipelineBase:GetSupportAssetClasses ``

Заполнить список всех ресурсов, которые может создать этот конвейер

Результат — `` void ``.

Категория — Interchange | Pipeline.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, EditorOnly, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PipelineSupportAssetClasses `` | `` TArray<UClass*> `` | out | — |

`` /Script/InterchangeCore.InterchangePipelineBase:GetSupportAssetClasses ``

## `` InterchangePipelineBase:IsReimportContext ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Pipeline.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/InterchangeCore.InterchangePipelineBase:IsReimportContext ``

## `` InterchangePipelineBase:ScriptedExecuteExportPipeline ``

Невиртуальный помощник, позволяющий схеме реализовать основанную на событии функцию.
Диспетчер Interchange вызывает эту функцию, а не виртуальную, вызываемую реализацией по умолчанию.

Результат — `` void ``.

Категория — Interchange | Pipeline.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | — | — |

`` /Script/InterchangeCore.InterchangePipelineBase:ScriptedExecuteExportPipeline ``

## `` InterchangePipelineBase:ScriptedExecutePipeline ``

ScriptedExecutePipeline вызывается после переноса и до анализа графа для вызова фабрики.
Здесь следует создавать узел фабрики с помощью конвейера.
Каждый узел фабрики представляет создаваемый ресурс Unreal, который будет создаваться фабрикой обмена.
@note — FTaskPipeline вызывает эту функцию, а не виртуальную, которая вызывается реализацией по умолчанию.

Результат — `` void ``.

Категория — Interchange | Pipeline.

Флаги — RequiredAPI, Native, Event, Public, HasOutParms, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | — | — |
| `` SourceDatas `` | `` TArray<UInterchangeSourceData*> `` | out, reference, const | — |
| `` ContentBasePath `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangePipelineBase:ScriptedExecutePipeline ``

## `` InterchangePipelineBase:ScriptedExecutePostBroadcastPipeline ``

ScriptedExecutePostBroadcastPipeline вызывается после полного импорта ресурса и вызова трансляции.
Это может быть полезно, если вам по какой-либо причине необходимо выгрузить ресурс (необходимо выгрузить ссылку на уровень по экземпляру уровня).
@note — FTaskCompletion_GameThread вызывает эту функцию, а не виртуальную, которая вызывается реализацией по умолчанию.

Результат — `` void ``.

Категория — Interchange | Pipeline.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | const | — |
| `` FactoryNodeKey `` | `` FString `` | — | — |
| `` CreatedAsset `` | `` UObject* `` | — | — |
| `` bIsAReimport `` | `` bool `` | — | — |

`` /Script/InterchangeCore.InterchangePipelineBase:ScriptedExecutePostBroadcastPipeline ``

## `` InterchangePipelineBase:ScriptedExecutePostFactoryPipeline ``

ScriptedExecutePostFactoryPipeline вызывается после того, как фабрика создаёт ресурс Unreal, но до того, как она вызывает PostEditChange.
@note — Задача FTaskPreCompletion вызывает эту функцию, а не виртуальную, которая вызывается реализацией по умолчанию.

Результат — `` void ``.

Категория — Interchange | Pipeline.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | const | — |
| `` FactoryNodeKey `` | `` FString `` | — | — |
| `` CreatedAsset `` | `` UObject* `` | — | — |
| `` bIsAReimport `` | `` bool `` | — | — |

`` /Script/InterchangeCore.InterchangePipelineBase:ScriptedExecutePostFactoryPipeline ``

## `` InterchangePipelineBase:ScriptedExecutePostImportPipeline ``

ScriptedExecutePostImportPipeline вызывается после полного импорта ресурса, когда уже выполнен вызов PostEditChange.
Может быть удобно, если для завершения настройки ресурса требуются данные сборки другого ресурса.
@example — Для правильного построения PhysicsAsset требуются данные отрисовки скелетной сетки.
@note — FTaskPostImport вызывает эту функцию, а не виртуальную, которая вызывается реализацией по умолчанию.

Результат — `` void ``.

Категория — Interchange | Pipeline.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BaseNodeContainer `` | `` UInterchangeBaseNodeContainer* `` | const | — |
| `` FactoryNodeKey `` | `` FString `` | — | — |
| `` CreatedAsset `` | `` UObject* `` | — | — |
| `` bIsAReimport `` | `` bool `` | — | — |

`` /Script/InterchangeCore.InterchangePipelineBase:ScriptedExecutePostImportPipeline ``

## `` InterchangePipelineBase:ScriptedGetPipelineDisplayName ``

Эта функция вызывается, если нужно внести конвейер в список в диалоговом окне импорта. Если не используется переопределение, то по умолчанию эта функция ищет в
указанном конвейере FString UPROPERTY с названием "PipelineDisplayName" и возвращает значение свойства. Если FString отсутсвует, то UPROPERTY вызывает "PipelineDisplayName». Функция возвращает
название ресурса конвейера (UObject::GetName).

При создании конвейера (c++, python или blueprint) вы можете просто добавить название UPROPERTY "PipelineDisplayName" в конвейер; переопределять функцию не нужно.
Используйте ту же категорию, что и у других вариантов, и поместите её в наверх.
Метатег StandAlonePipelineProperty скроет СВОЙСТВО, если ваш конвейер является подобъектом другого конвейера при вызове диалогового окна импорта.
Благодаря метатегу PipelineInternalEditionData свойство отображается только при редактировании объекта конвейера (и скрыто при вызове диалогового окна импорта).


UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Текстуры", meta = (StandAlonePipelineProperty = "True", PipelineInternalEditionData = "True"))
FString PipelineDisplayName;

Результат — `` FString ``.

Категория — Interchange | Pipeline.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangePipelineBase:ScriptedGetPipelineDisplayName ``

## `` InterchangePipelineBase:ScriptedSetReimportSourceIndex ``

Невиртуальный помощник, позволяющий схеме реализовать основанную на событии функцию.
платформа Interchange вызывает эту функцию, а не виртуальную, вызываемую реализацией по умолчанию.

Результат — `` void ``.

Категория — Interchange | Pipeline.

Флаги — RequiredAPI, Native, Event, Public, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ReimportObjectClass `` | `` UClass* `` | — | — |
| `` SourceFileIndex `` | `` int32 `` | const | — |

`` /Script/InterchangeCore.InterchangePipelineBase:ScriptedSetReimportSourceIndex ``

## `` InterchangePipelineBase:SupportReimport ``

Если возвращается true, этот конвейер будет сохранен в данных импорта ресурсов.
Этот конвейер будет повторно использоваться при повторном импорте ресурса.
Если false, то это, вероятно, вспомогательный конвейер отладки, который не надо сохранять в ресурсах.

Результат — `` bool ``.

Категория — Interchange | Pipeline.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangePipelineBase:SupportReimport ``

## `` InterchangeSourceData:GetAllContextObjectTags ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Категория — Interchange | Import Manager.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeSourceData:GetAllContextObjectTags ``

## `` InterchangeSourceData:GetContextObjectByTag ``

В метаданных движка назначение этой функции не описано.

Результат — `` UObject* ``.

Категория — Interchange | Import Manager.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Tag `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeSourceData:GetContextObjectByTag ``

## `` InterchangeSourceData:GetFilename ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — Interchange | Import Manager.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeSourceData:GetFilename ``

## `` InterchangeSourceData:RemoveAllContextObjects ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Import Manager.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

`` /Script/InterchangeCore.InterchangeSourceData:RemoveAllContextObjects ``

## `` InterchangeSourceData:SetContextObjectByTag ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Import Manager.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Tag `` | `` FString `` | — | — |
| `` Object `` | `` UObject* `` | — | — |

`` /Script/InterchangeCore.InterchangeSourceData:SetContextObjectByTag ``

## `` InterchangeSourceData:SetFilename ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Import Manager.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFilename `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeSourceData:SetFilename ``

## `` InterchangeSourceNode:GetCustomAlignSkeletalMeshInScene ``

Получает; SkeletalMesh требует, чтобы преобразования сцены были выровнены по скелету.
      Если false, то Skeleton и SkeletalMesh должны быть уже выровнены на уровне ресурса.
      (перед композицией сцены)
Например:
              true:=FBX
              false:=glTF

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AlignSkeletalMeshInScene `` | `` bool `` | out | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetCustomAlignSkeletalMeshInScene ``

## `` InterchangeSourceNode:GetCustomAllowSceneRootAsJoint ``

Получает информацию, или нет при обработке скелета SceneRoot в качестве шарнира (корневого узла), когда импорт выполняется как скелетный.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bAllowSceneRootAsJoint `` | `` bool `` | out | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetCustomAllowSceneRootAsJoint ``

## `` InterchangeSourceNode:GetCustomAnimatedTimeEnd ``

Запросить момент окончания исходной анимации.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` double `` | out | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetCustomAnimatedTimeEnd ``

## `` InterchangeSourceNode:GetCustomAnimatedTimeStart ``

Запросить момент начала исходной анимации.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` double `` | out | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetCustomAnimatedTimeStart ``

## `` InterchangeSourceNode:GetCustomAxisConversionInverseTransform ``

Запросить преобразование изменения направления оси (используется в основном для расчётов преобразования держателей).

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AxisConversionInverseTransform `` | `` FTransform `` | out | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetCustomAxisConversionInverseTransform ``

## `` InterchangeSourceNode:GetCustomImportUnusedMaterial ``

Запросить необходимость импорта материалов, которые не используются.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetCustomImportUnusedMaterial ``

## `` InterchangeSourceNode:GetCustomNaniteTriangleThreshold ``

Получает минимальное количество треугольников, которые нужны сетке для возможности включить для неё Nanite, когда для bBuildNanite стоит true в конвейере статичной сетки.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MinNumTriangles `` | `` int64 `` | out | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetCustomNaniteTriangleThreshold ``

## `` InterchangeSourceNode:GetCustomReimportStrategyFlags ``

Получить стратегию повторного импорта на основе EReimportStrategyFlags

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StrategyFlag `` | `` uint8 `` | out | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetCustomReimportStrategyFlags ``

## `` InterchangeSourceNode:GetCustomSkeletalMeshFrontAxis ``

Получить значение передней оси, используемой при импортировании скелетных сеток.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` uint8 `` | out | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetCustomSkeletalMeshFrontAxis ``

## `` InterchangeSourceNode:GetCustomSourceFrameRateDenominator ``

Запросить знаменатель исходной частоты кадров.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetCustomSourceFrameRateDenominator ``

## `` InterchangeSourceNode:GetCustomSourceFrameRateNumerator ``

Запросить числитель исходной частоты кадров.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetCustomSourceFrameRateNumerator ``

## `` InterchangeSourceNode:GetCustomSourceTimelineEnd ``

Запросить момент окончания временной шкалы источника.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` double `` | out | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetCustomSourceTimelineEnd ``

## `` InterchangeSourceNode:GetCustomSourceTimelineStart ``

Запросить момент начала исходной временной шкалы.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` double `` | out | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetCustomSourceTimelineStart ``

## `` InterchangeSourceNode:GetCustomSubPathPrefix ``

Получает префикс, который нужно добавить к пользовательским атрибутам SubPath узла фабрики.
Например, он может содержать название импортированной сцены, на основе которого будет создана дополнительная папка контента с таким же именем
для хранения импортированных ресурсов.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Prefix `` | `` FString `` | out | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetCustomSubPathPrefix ``

## `` InterchangeSourceNode:GetCustomUseAssetTypeSubPathSuffix ``

Получает информацию о необходимости добавлять суффикс с названием категории ресурса к
пользовательскому атрибуту вспомогательного пути при импорте в узлы фабрики. Например, если этот параметр включён, импортированные ресурсы StaticMesh будут помещены в
дополнительную папку контента с именем "StaticMeshes".

Обратите внимание, что для всех узлов фабрики, создаваемых универсальным конвейером ресурсов, это выполняется автоматически,
а для узлов фабрики, создаваемых другими конвейерами, требуется вручную вызвать
FillSubPathFromSourceNode() из InterchangePipelineHelper.h.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Suffix `` | `` bool `` | out | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetCustomUseAssetTypeSubPathSuffix ``

## `` InterchangeSourceNode:GetExtraInformation ``

Получить дополнительную информацию, которую мы хотим показать на панели конфигурации (например, информацию о файле).

Результат — `` void ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutExtraInformation `` | `` TMap<FString,FString> `` | out | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetExtraInformation ``

## `` InterchangeSourceNode:GetUniqueInstance ``

Эта функция должна использоваться конвейерами, чтобы избежать создания узла. Если уникальный экземпляр не существует, возвращается nullptr.

Результат — `` UInterchangeSourceNode* ``.

Категория — Interchange | Node | source.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NodeContainer `` | `` UInterchangeBaseNodeContainer* `` | const | — |

`` /Script/InterchangeCore.InterchangeSourceNode:GetUniqueInstance ``

## `` InterchangeSourceNode:InitializeSourceNode ``

Инициализировать базовые данные узла. Добавляет узел в NodeContainer.
@param UniqueID — уникальный идентификатор этого узла.
@param DisplayLabel — название узла.

Результат — `` void ``.

Категория — Interchange | Node | source.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UniqueID `` | `` FString `` | — | — |
| `` DisplayLabel `` | `` FString `` | — | — |
| `` NodeContainer `` | `` UInterchangeBaseNodeContainer* `` | — | — |

`` /Script/InterchangeCore.InterchangeSourceNode:InitializeSourceNode ``

## `` InterchangeSourceNode:RemoveExtraInformation ``

Удалить дополнительную информацию, которую мы не хотим показать на панели конфигурации.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeSourceNode:RemoveExtraInformation ``

## `` InterchangeSourceNode:SetCustomAlignSkeletalMeshInScene ``

Определяет, требуется ли для скелетной сетки выравнивание преобразований сцены по скелету.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AlignSkeletalMeshInScene `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeSourceNode:SetCustomAlignSkeletalMeshInScene ``

## `` InterchangeSourceNode:SetCustomAllowSceneRootAsJoint ``

Определяет, следует ли при обработке скелета принимать SceneRoot в качестве шарнира (корневого узла), когда импорт выполняется принудительно как скелетный.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bAllowSceneRootAsJoint `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeSourceNode:SetCustomAllowSceneRootAsJoint ``

## `` InterchangeSourceNode:SetCustomAnimatedTimeEnd ``

Задать момент окончания исходной анимации.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` double `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeSourceNode:SetCustomAnimatedTimeEnd ``

## `` InterchangeSourceNode:SetCustomAnimatedTimeStart ``

Задать момент начала исходной анимации.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` double `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeSourceNode:SetCustomAnimatedTimeStart ``

## `` InterchangeSourceNode:SetCustomAxisConversionInverseTransform ``

Задать преобразование изменения направления оси (используется в основном для расчетов преобразования держателей).

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AxisConversionInverseTransform `` | `` FTransform `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeSourceNode:SetCustomAxisConversionInverseTransform ``

## `` InterchangeSourceNode:SetCustomImportUnusedMaterial ``

Выбрать, нужно или нет импортировать материалы, которые не используются.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeSourceNode:SetCustomImportUnusedMaterial ``

## `` InterchangeSourceNode:SetCustomNaniteTriangleThreshold ``

Задаёт минимальное количество треугольников, которые нужны сетке для возможности включить для неё Nanite, когда для bBuildNanite стоит true в конвейере статичной сетки.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MinNumTriangles `` | `` int64 `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeSourceNode:SetCustomNaniteTriangleThreshold ``

## `` InterchangeSourceNode:SetCustomReimportStrategyFlags ``

Задать стратегию повторного импорта на основе EReimportStrategyFlags

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StrategyFlag `` | `` uint8 `` | — | — |

`` /Script/InterchangeCore.InterchangeSourceNode:SetCustomReimportStrategyFlags ``

## `` InterchangeSourceNode:SetCustomSkeletalMeshFrontAxis ``

Задать значение оси, направленной вперёд, используемой при импорте скелетных сеток.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` uint8 `` | — | — |

`` /Script/InterchangeCore.InterchangeSourceNode:SetCustomSkeletalMeshFrontAxis ``

## `` InterchangeSourceNode:SetCustomSourceFrameRateDenominator ``

Задать знаменатель исходной частоты кадров.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeSourceNode:SetCustomSourceFrameRateDenominator ``

## `` InterchangeSourceNode:SetCustomSourceFrameRateNumerator ``

Задать числитель исходной частоты кадров.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` int32 `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeSourceNode:SetCustomSourceFrameRateNumerator ``

## `` InterchangeSourceNode:SetCustomSourceTimelineEnd ``

Задать момент окончания исходной временной шкалы.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` double `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeSourceNode:SetCustomSourceTimelineEnd ``

## `` InterchangeSourceNode:SetCustomSourceTimelineStart ``

Задать момент начала исходной временной шкалы.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AttributeValue `` | `` double `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeSourceNode:SetCustomSourceTimelineStart ``

## `` InterchangeSourceNode:SetCustomSubPathPrefix ``

Задаёт префикс, который нужно добавить к пользовательским атрибутам SubPath узла фабрики.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Prefix `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeSourceNode:SetCustomSubPathPrefix ``

## `` InterchangeSourceNode:SetCustomUseAssetTypeSubPathSuffix ``

Указывает, добавлять или нет суффикс с названием категории ресурса к
пользовательскому атрибуту вспомогательного пути при импорте в узлы фабрики.

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Suffix `` | `` bool `` | out, reference, const | — |

`` /Script/InterchangeCore.InterchangeSourceNode:SetCustomUseAssetTypeSubPathSuffix ``

## `` InterchangeSourceNode:SetExtraInformation ``

Задать дополнительную информацию, которую мы хотим показать на панели конфигурации (например, информацию о файле).

Результат — `` bool ``.

Категория — Interchange | Node | Source.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FString `` | — | — |
| `` Value `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeSourceNode:SetExtraInformation ``

## `` InterchangeTranslatorBase:CanImportSourceData ``

возвращает значение true, если данный транслятор может перенести указанные исходные данные.

Результат — `` bool ``.

Категория — Interchange | Translator.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSourceData `` | `` UInterchangeSourceData* `` | const | — |

`` /Script/InterchangeCore.InterchangeTranslatorBase:CanImportSourceData ``

## `` InterchangeTranslatorBase:GetSettings ``

Вернуть настройки этого транслятора

Результат — `` UInterchangeTranslatorSettings* ``.

Категория — Interchange | Translator.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeTranslatorBase:GetSettings ``

## `` InterchangeTranslatorBase:GetSourceData ``

Получить связанные исходные данные для этого транслятора.

Результат — `` UInterchangeSourceData* ``.

Категория — Interchange | Translator.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeTranslatorBase:GetSourceData ``

## `` InterchangeTranslatorBase:GetSupportedAssetTypes ``

В метаданных движка назначение этой функции не описано.

Результат — `` EInterchangeTranslatorAssetType ``.

Категория — Interchange | Translator.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeTranslatorBase:GetSupportedAssetTypes ``

## `` InterchangeTranslatorBase:GetSupportedFormats ``

Список форматов, поддерживаемых транслятором. Каждая запись имеет вид "ext;Description", где ext — расширение файла.

Результат — `` TArray<FString> ``.

Категория — Interchange | Translator.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeTranslatorBase:GetSupportedFormats ``

## `` InterchangeTranslatorBase:GetTranslatorType ``

Определяет возможности транслятора.

Результат — `` EInterchangeTranslatorType ``.

Категория — Interchange | Translator.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/InterchangeCore.InterchangeTranslatorBase:GetTranslatorType ``

## `` InterchangeTranslatorBase:SetSettings ``

При повторном импорте задаются настройки, если они существуют в UInterchangeAssetImportData.

Результат — `` void ``.

Категория — Interchange | Translator.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeTranslatorSettings `` | `` UInterchangeTranslatorSettings* `` | const | — |

`` /Script/InterchangeCore.InterchangeTranslatorBase:SetSettings ``

## `` InterchangeTranslatorSettings:LoadSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/InterchangeCore.InterchangeTranslatorSettings:LoadSettings ``

## `` InterchangeTranslatorSettings:SaveSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/InterchangeCore.InterchangeTranslatorSettings:SaveSettings ``

## `` InterchangeUserDefinedAttributesAPI:CreateUserDefinedAttribute_Boolean ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | UserDefinedAttribute.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | — | — |
| `` UserDefinedAttributeName `` | `` FString `` | — | — |
| `` Value `` | `` bool `` | out, reference, const | — |
| `` PayloadKey `` | `` FString `` | — | — |
| `` RequiresDelegate `` | `` bool `` | — | `` false `` |

`` /Script/InterchangeCore.InterchangeUserDefinedAttributesAPI:CreateUserDefinedAttribute_Boolean ``

## `` InterchangeUserDefinedAttributesAPI:CreateUserDefinedAttribute_Double ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | UserDefinedAttribute.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | — | — |
| `` UserDefinedAttributeName `` | `` FString `` | — | — |
| `` Value `` | `` double `` | out, reference, const | — |
| `` PayloadKey `` | `` FString `` | — | — |
| `` RequiresDelegate `` | `` bool `` | — | `` false `` |

`` /Script/InterchangeCore.InterchangeUserDefinedAttributesAPI:CreateUserDefinedAttribute_Double ``

## `` InterchangeUserDefinedAttributesAPI:CreateUserDefinedAttribute_FString ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | UserDefinedAttribute.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | — | — |
| `` UserDefinedAttributeName `` | `` FString `` | — | — |
| `` Value `` | `` FString `` | — | — |
| `` PayloadKey `` | `` FString `` | — | — |
| `` RequiresDelegate `` | `` bool `` | — | `` false `` |

`` /Script/InterchangeCore.InterchangeUserDefinedAttributesAPI:CreateUserDefinedAttribute_FString ``

## `` InterchangeUserDefinedAttributesAPI:CreateUserDefinedAttribute_Float ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | UserDefinedAttribute.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | — | — |
| `` UserDefinedAttributeName `` | `` FString `` | — | — |
| `` Value `` | `` float `` | out, reference, const | — |
| `` PayloadKey `` | `` FString `` | — | — |
| `` RequiresDelegate `` | `` bool `` | — | `` false `` |

`` /Script/InterchangeCore.InterchangeUserDefinedAttributesAPI:CreateUserDefinedAttribute_Float ``

## `` InterchangeUserDefinedAttributesAPI:CreateUserDefinedAttribute_Int32 ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | UserDefinedAttribute.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | — | — |
| `` UserDefinedAttributeName `` | `` FString `` | — | — |
| `` Value `` | `` int32 `` | out, reference, const | — |
| `` PayloadKey `` | `` FString `` | — | — |
| `` RequiresDelegate `` | `` bool `` | — | `` false `` |

`` /Script/InterchangeCore.InterchangeUserDefinedAttributesAPI:CreateUserDefinedAttribute_Int32 ``

## `` InterchangeUserDefinedAttributesAPI:DuplicateAllUserDefinedAttribute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Node | UserDefinedAttribute.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeSourceNode `` | `` UInterchangeBaseNode* `` | const | — |
| `` InterchangeDestinationNode `` | `` UInterchangeBaseNode* `` | — | — |
| `` bAddSourceNodeName `` | `` bool `` | — | — |

`` /Script/InterchangeCore.InterchangeUserDefinedAttributesAPI:DuplicateAllUserDefinedAttribute ``

## `` InterchangeUserDefinedAttributesAPI:GetUserDefinedAttributeInfos ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Interchange | Node | UserDefinedAttribute.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | const | — |
| `` UserDefinedAttributeInfos `` | `` TArray<FInterchangeUserDefinedAttributeInfo> `` | out | — |

`` /Script/InterchangeCore.InterchangeUserDefinedAttributesAPI:GetUserDefinedAttributeInfos ``

## `` InterchangeUserDefinedAttributesAPI:GetUserDefinedAttribute_Boolean ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | UserDefinedAttribute.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | const | — |
| `` UserDefinedAttributeName `` | `` FString `` | — | — |
| `` OutValue `` | `` bool `` | out | — |
| `` OutPayloadKey `` | `` FString `` | out | — |

`` /Script/InterchangeCore.InterchangeUserDefinedAttributesAPI:GetUserDefinedAttribute_Boolean ``

## `` InterchangeUserDefinedAttributesAPI:GetUserDefinedAttribute_Double ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | UserDefinedAttribute.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | const | — |
| `` UserDefinedAttributeName `` | `` FString `` | — | — |
| `` OutValue `` | `` double `` | out | — |
| `` OutPayloadKey `` | `` FString `` | out | — |

`` /Script/InterchangeCore.InterchangeUserDefinedAttributesAPI:GetUserDefinedAttribute_Double ``

## `` InterchangeUserDefinedAttributesAPI:GetUserDefinedAttribute_FString ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | UserDefinedAttribute.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | const | — |
| `` UserDefinedAttributeName `` | `` FString `` | — | — |
| `` OutValue `` | `` FString `` | out | — |
| `` OutPayloadKey `` | `` FString `` | out | — |

`` /Script/InterchangeCore.InterchangeUserDefinedAttributesAPI:GetUserDefinedAttribute_FString ``

## `` InterchangeUserDefinedAttributesAPI:GetUserDefinedAttribute_Float ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | UserDefinedAttribute.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | const | — |
| `` UserDefinedAttributeName `` | `` FString `` | — | — |
| `` OutValue `` | `` float `` | out | — |
| `` OutPayloadKey `` | `` FString `` | out | — |

`` /Script/InterchangeCore.InterchangeUserDefinedAttributesAPI:GetUserDefinedAttribute_Float ``

## `` InterchangeUserDefinedAttributesAPI:GetUserDefinedAttribute_Int32 ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Interchange | Node | UserDefinedAttribute.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | const | — |
| `` UserDefinedAttributeName `` | `` FString `` | — | — |
| `` OutValue `` | `` int32 `` | out | — |
| `` OutPayloadKey `` | `` FString `` | out | — |

`` /Script/InterchangeCore.InterchangeUserDefinedAttributesAPI:GetUserDefinedAttribute_Int32 ``

## `` InterchangeUserDefinedAttributesAPI:RemoveUserDefinedAttribute ``

Удалить упомянутый атрибут, указанный пользователем.
@param UserDefinedAttributeName Название определяемого пользователем атрибута для удаления.
@return — Принимает значение true, если атрибут существует и был удалён, или если атрибут не существует. Возвращает значение false, если атрибут существует, но его не получилось удалить.
Примечание: определяемые пользователем атрибуты — это настраиваемые пользовательские атрибуты перенесённого узла создания цифрового контента (например, дополнительные атрибуты в Maya).
       Ключ полезных данных указывает на полезные данные FRichCurve.

Результат — `` bool ``.

Категория — Interchange | Node | UserDefinedAttribute.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InterchangeNode `` | `` UInterchangeBaseNode* `` | — | — |
| `` UserDefinedAttributeName `` | `` FString `` | — | — |

`` /Script/InterchangeCore.InterchangeUserDefinedAttributesAPI:RemoveUserDefinedAttribute ``

