# MaterialEditor

[Все модули](README.md)

## `` MaterialEditingLibrary:ClearAllMaterialInstanceParameters ``

Очищает все параметры материала, установленные этим экземпляром материала

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:ClearAllMaterialInstanceParameters ``

## `` MaterialEditingLibrary:ConnectMaterialExpressions ``

Создать соединение между двумя материальными выражениями
@param  FromExpression          Выражение, с которого выполняется соединение
@param  FromOutputName          Название выхода FromExpression для установления соединения с него. Оставить пустым, чтобы использовать первый выход.
@param  ToExpression            Выражение, с которым выполняется соединение
@param  ToInputName                     Наименование входа ToExpression, с которым необходимо установить соединение. Оставить пустым, чтобы использовать первый вход.

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromExpression `` | `` UMaterialExpression* `` | — | — |
| `` FromOutputName `` | `` FString `` | — | — |
| `` ToExpression `` | `` UMaterialExpression* `` | — | — |
| `` ToInputName `` | `` FString `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:ConnectMaterialExpressions ``

## `` MaterialEditingLibrary:ConnectMaterialProperty ``

Соединить выход выражения материала с одним из входов для свойства материала (например, рассеянный цвет, непрозрачность и т. д.)
@param  FromExpression          Выражение, с которого выполняется соединение
@param  FromOutputName          Название выхода FromExpression для установления соединения с него
@param  Property                        Вход свойства в материале для соединения с ним

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FromExpression `` | `` UMaterialExpression* `` | — | — |
| `` FromOutputName `` | `` FString `` | — | — |
| `` Property `` | `` TEnumAsByte<EMaterialProperty> `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:ConnectMaterialProperty ``

## `` MaterialEditingLibrary:CreateMaterialExpression ``

Создать новый узел выражения материала в пределах поставленного материала
@param  Material                        Ресурс материала, к которому добавляется выражение
@param  ExpressionClass         Класс выражения для добавления
@param  NodePosX                        Положение X нового узла положения
@param  NodePosY                        Положение Y нового узла положения

Результат — `` UMaterialExpression* ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |
| `` ExpressionClass `` | `` TSubclassOf<UMaterialExpression> `` | — | — |
| `` NodePosX `` | `` int32 `` | — | `` 0 `` |
| `` NodePosY `` | `` int32 `` | — | `` 0 `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:CreateMaterialExpression ``

## `` MaterialEditingLibrary:CreateMaterialExpressionInFunction ``

Создать новый узел выражения материала в пределах функции поставленного материала
@param  MaterialFunction        Ресурс функции материала, к которому добавляется выражение
@param  ExpressionClass         Класс выражения для добавления
@param  NodePosX                        Положение X нового узла положения
@param  NodePosY                        Положение Y нового узла положения

Результат — `` UMaterialExpression* ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialFunction `` | `` UMaterialFunction* `` | — | — |
| `` ExpressionClass `` | `` TSubclassOf<UMaterialExpression> `` | — | — |
| `` NodePosX `` | `` int32 `` | — | `` 0 `` |
| `` NodePosY `` | `` int32 `` | — | `` 0 `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:CreateMaterialExpressionInFunction ``

## `` MaterialEditingLibrary:DeleteAllMaterialExpressions ``

Удалить все выражения материала в предоставленном материале

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:DeleteAllMaterialExpressions ``

## `` MaterialEditingLibrary:DeleteAllMaterialExpressionsInFunction ``

Удалить все выражения материала в предоставленной функции материала

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialFunction `` | `` UMaterialFunction* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:DeleteAllMaterialExpressionsInFunction ``

## `` MaterialEditingLibrary:DeleteMaterialExpression ``

Удалить конкретное выражение из материала. Отключится от других выражений.

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |
| `` Expression `` | `` UMaterialExpression* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:DeleteMaterialExpression ``

## `` MaterialEditingLibrary:DeleteMaterialExpressionInFunction ``

Удалить конкретное выражение из функции материала. Отключится от других выражений.

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialFunction `` | `` UMaterialFunction* `` | — | — |
| `` Expression `` | `` UMaterialExpression* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:DeleteMaterialExpressionInFunction ``

## `` MaterialEditingLibrary:DeleteUnusedExpressions ``

Удалить все выражения, недоступные из любого выхода материала. Затем запустить повторное компилирование.

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:DeleteUnusedExpressions ``

## `` MaterialEditingLibrary:DisconnectMaterialExpressions ``

Отключить входной контакт выражения материала, удалив всё, что в данный момент к нему подключено.
@param ToExpression Выражение, входной контакт которого должен быть отключён
@param ToInputName Название отключаемого входного контакта.
@return true, если соединение было разорвано, false, если контакт уже был отключён или не найден

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ToExpression `` | `` UMaterialExpression* `` | — | — |
| `` ToInputName `` | `` FString `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:DisconnectMaterialExpressions ``

## `` MaterialEditingLibrary:DisconnectMaterialProperty ``

Отключить узел выражения, в данный момент подключённый к входу свойства материала (например, базовый цвет, шероховатость).
@param  Material        Ресурс материала для изменения
@param  Property        Вход свойства материала для отключения
@return true, если соединение было разорвано, false, если вход уже был отключён

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |
| `` Property `` | `` TEnumAsByte<EMaterialProperty> `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:DisconnectMaterialProperty ``

## `` MaterialEditingLibrary:DuplicateMaterialExpression ``

Копирует указанное выражение материала, добавляя его к тому же материалу / функции материала и копируя параметры.
Примечание: временные свойства не дублируются (например, GraphNode).

@param  Material                        Ресурс материала, к которому добавляется выражение
@param  MaterialFunction        Указывается при добавлении выражения к MaterialFunction, используется как внешний элемент для нового объекта выражения
@param  SourceExpression        Копируемое выражение

Результат — `` UMaterialExpression* ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |
| `` MaterialFunction `` | `` UMaterialFunction* `` | — | — |
| `` Expression `` | `` UMaterialExpression* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:DuplicateMaterialExpression ``

## `` MaterialEditingLibrary:GetChildInstances ``

Получает все прямые дочерние экземпляры материалов

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Parent `` | `` UMaterialInterface* `` | — | — |
| `` ChildInstances `` | `` TArray<FAssetData> `` | out | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetChildInstances ``

## `` MaterialEditingLibrary:GetInputNodeOutputNameForMaterialExpression ``

Получить имя выходных данных для узла ввода, подключённого к MaterialExpression, от редактора активного материала

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialExpression `` | `` UMaterialExpression* `` | — | — |
| `` InputNode `` | `` UMaterialExpression* `` | — | — |
| `` OutputName `` | `` FString `` | out | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetInputNodeOutputNameForMaterialExpression ``

## `` MaterialEditingLibrary:GetInputsForMaterialExpression ``

Получить набор узлов, выступающих как вводы для узла, от редактора активного материала

Результат — `` TArray<UMaterialExpression*> ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |
| `` MaterialExpression `` | `` UMaterialExpression* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetInputsForMaterialExpression ``

## `` MaterialEditingLibrary:GetInputsForMaterialFunctionExpression ``

Получить набор узлов, выступающих входами для узла в графе функции материала

Результат — `` TArray<UMaterialExpression*> ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialFunction `` | `` UMaterialFunction* `` | — | — |
| `` MaterialExpression `` | `` UMaterialExpression* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetInputsForMaterialFunctionExpression ``

## `` MaterialEditingLibrary:GetMaterialDefaultScalarParameterValue ``

Получить скалярное (с плавающей запятой) значение параметра по умолчанию из материала

Результат — `` float ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialDefaultScalarParameterValue ``

## `` MaterialEditingLibrary:GetMaterialDefaultStaticSwitchParameterValue ``

Получить значение параметра статичного переключателя по умолчанию из материала

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialDefaultStaticSwitchParameterValue ``

## `` MaterialEditingLibrary:GetMaterialDefaultTextureParameterValue ``

Получить значение параметра текстуры по умолчанию из материала

Результат — `` UTexture* ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialDefaultTextureParameterValue ``

## `` MaterialEditingLibrary:GetMaterialDefaultVectorParameterValue ``

Получить значение параметра вектора по умолчанию из материала

Результат — `` FLinearColor ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialDefaultVectorParameterValue ``

## `` MaterialEditingLibrary:GetMaterialExpressionInputNames ``

Получить массив имён входных контактов для выражения материала

Результат — `` TArray<FString> ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialExpression `` | `` UMaterialExpression* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialExpressionInputNames ``

## `` MaterialEditingLibrary:GetMaterialExpressionInputTypes ``

Получить массив типов входных контактов для выражения материала

Результат — `` TArray<int32> ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialExpression `` | `` UMaterialExpression* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialExpressionInputTypes ``

## `` MaterialEditingLibrary:GetMaterialExpressionNodePosition ``

Получить положение узла MaterialExpression.

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialExpression `` | `` UMaterialExpression* `` | — | — |
| `` NodePosX `` | `` int32 `` | out | — |
| `` NodePosY `` | `` int32 `` | out | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialExpressionNodePosition ``

## `` MaterialEditingLibrary:GetMaterialExpressionOutputNames ``

Получить массив имён выходных контактов для выражения материала

Результат — `` TArray<FString> ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialExpression `` | `` UMaterialExpression* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialExpressionOutputNames ``

## `` MaterialEditingLibrary:GetMaterialExpressions ``

возвращает выражения, содержащиеся в этом материале. Не включает вложенные выражения.

Результат — `` TArray<UMaterialExpression*> ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | const | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialExpressions ``

## `` MaterialEditingLibrary:GetMaterialFunctionExpressions ``

возвращает выражения, содержащиеся в функции этого материала. Не включает вложенные выражения.

Результат — `` TArray<UMaterialExpression*> ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialFunction `` | `` UMaterialFunction* `` | const | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialFunctionExpressions ``

## `` MaterialEditingLibrary:GetMaterialInstanceRuntimeVirtualTextureParameterValue ``

Получить значение текущего параметра текстуры из экземпляра материала

Результат — `` URuntimeVirtualTexture* ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Association `` | `` TEnumAsByte<EMaterialParameterAssociation> `` | — | `` GlobalParameter `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialInstanceRuntimeVirtualTextureParameterValue ``

## `` MaterialEditingLibrary:GetMaterialInstanceScalarParameterValue ``

Получить текущее скалярное (с плавающей запятой) значение параметра из материала

Результат — `` float ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Association `` | `` TEnumAsByte<EMaterialParameterAssociation> `` | — | `` GlobalParameter `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialInstanceScalarParameterValue ``

## `` MaterialEditingLibrary:GetMaterialInstanceSparseVolumeTextureParameterValue ``

Получить значение текущего параметра текстуры из экземпляра материала

Результат — `` USparseVolumeTexture* ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Association `` | `` TEnumAsByte<EMaterialParameterAssociation> `` | — | `` GlobalParameter `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialInstanceSparseVolumeTextureParameterValue ``

## `` MaterialEditingLibrary:GetMaterialInstanceStaticSwitchParameterValue ``

Получить значение текущего параметра статичного переключателя из экземпляра материала

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Association `` | `` TEnumAsByte<EMaterialParameterAssociation> `` | — | `` GlobalParameter `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialInstanceStaticSwitchParameterValue ``

## `` MaterialEditingLibrary:GetMaterialInstanceTextureParameterValue ``

Получить значение текущего параметра текстуры из экземпляра материала

Результат — `` UTexture* ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Association `` | `` TEnumAsByte<EMaterialParameterAssociation> `` | — | `` GlobalParameter `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialInstanceTextureParameterValue ``

## `` MaterialEditingLibrary:GetMaterialInstanceVectorParameterValue ``

Получить значение текущего параметра вектора из экземпляра материала

Результат — `` FLinearColor ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Association `` | `` TEnumAsByte<EMaterialParameterAssociation> `` | — | `` GlobalParameter `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialInstanceVectorParameterValue ``

## `` MaterialEditingLibrary:GetMaterialPropertyInputNode ``

Получить узел, предоставляющий вывод для указанного свойства материала из активного редактора материала

Результат — `` UMaterialExpression* ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |
| `` Property `` | `` TEnumAsByte<EMaterialProperty> `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialPropertyInputNode ``

## `` MaterialEditingLibrary:GetMaterialPropertyInputNodeOutputName ``

Получить название вывода узла, предоставляющего вывод для указанного свойства материала из активного редактора материала

Результат — `` FString ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |
| `` Property `` | `` TEnumAsByte<EMaterialProperty> `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialPropertyInputNodeOutputName ``

## `` MaterialEditingLibrary:GetMaterialSelectedNodes ``

Получить набор выбранных узлов от редактора активного материала

Результат — `` TSet<UObject*> ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialSelectedNodes ``

## `` MaterialEditingLibrary:GetMaterialUsedTextures ``

Получить список текстур, используемых материалом

Результат — `` TArray<UTexture*> ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialInterface `` | `` UMaterialInterface* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialUsedTextures ``

## `` MaterialEditingLibrary:GetMaterialsReferencingFunction ``

Получает все материалы, использующие функцию материала

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFunction `` | `` UMaterialFunction* `` | — | — |
| `` OutMaterials `` | `` TArray<FAssetData> `` | out | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetMaterialsReferencingFunction ``

## `` MaterialEditingLibrary:GetNaniteOverrideMaterial ``

Возвращает любой материал переопределения Nanite для заданного материала

Результат — `` UMaterialInterface* ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetNaniteOverrideMaterial ``

## `` MaterialEditingLibrary:GetNumMaterialExpressions ``

Возвращает количество выражений материала в предоставленном материале

Результат — `` int32 ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | const | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetNumMaterialExpressions ``

## `` MaterialEditingLibrary:GetNumMaterialExpressionsInFunction ``

Возвращает количество выражений материала в предоставленном материале

Результат — `` int32 ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialFunction `` | `` UMaterialFunction* `` | const | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetNumMaterialExpressionsInFunction ``

## `` MaterialEditingLibrary:GetNumShaderTypes ``

Возвращает количество типов шейдеров для заданного материала (включая типы шейдеров конвейера).

Результат — `` int32 ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetNumShaderTypes ``

## `` MaterialEditingLibrary:GetScalarParameterNames ``

Получает все имена скалярных параметров

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` ParameterNames `` | `` TArray<FName> `` | out | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetScalarParameterNames ``

## `` MaterialEditingLibrary:GetScalarParameterSource ``

Возвращает путь к ресурсу, в котором появился параметр, а также значения true / false, если он был найден
@param  Material        Материал или экземпляр материала, в котором требуется найти параметр
@param  ParameterName           Имя параметра
@param ParameterSource         Мягкая ссылка на объект ресурса, в котором появился параметр
@return Найден параметр в этом материале или нет

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` ParameterName `` | `` FName `` | const | — |
| `` ParameterSource `` | `` FSoftObjectPath `` | out | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetScalarParameterSource ``

## `` MaterialEditingLibrary:GetStaticSwitchParameterNames ``

Получает все имена параметров статичного переключателя

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` ParameterNames `` | `` TArray<FName> `` | out | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetStaticSwitchParameterNames ``

## `` MaterialEditingLibrary:GetStaticSwitchParameterSource ``

Возвращает путь к ресурсу, в котором появился параметр, а также значения true / false, если он был найден
@param  Material        Материал или экземпляр материала, в котором требуется найти параметр
@param  ParameterName           Имя параметра
@param ParameterSource         Мягкая ссылка на объект ресурса, в котором появился параметр
@return Найден параметр в этом материале или нет

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` ParameterName `` | `` FName `` | const | — |
| `` ParameterSource `` | `` FSoftObjectPath `` | out | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetStaticSwitchParameterSource ``

## `` MaterialEditingLibrary:GetStatistics ``

Возвращает статистику для указанного материала

Результат — `` FMaterialStatistics ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetStatistics ``

## `` MaterialEditingLibrary:GetTextureParameterNames ``

Получает все имена параметров текстур

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` ParameterNames `` | `` TArray<FName> `` | out | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetTextureParameterNames ``

## `` MaterialEditingLibrary:GetTextureParameterSource ``

Возвращает путь к ресурсу, в котором появился параметр, а также значения true/false, если он был найден
@param  Material        Материал или экземпляр материала, в котором вы хотите найти параметр
@param  ParameterName           Имя параметра
@param  ParameterSource         Мягкая ссылка на объект ресурса, в котором появляется параметр
@return Найден параметр в этом материале или нет

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` ParameterName `` | `` FName `` | const | — |
| `` ParameterSource `` | `` FSoftObjectPath `` | out | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetTextureParameterSource ``

## `` MaterialEditingLibrary:GetUsedTextures ``

Получить список текстур, используемых материалом

Результат — `` TArray<UTexture*> ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetUsedTextures ``

## `` MaterialEditingLibrary:GetVectorParameterNames ``

Получает все названия векторных параметров

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` ParameterNames `` | `` TArray<FName> `` | out | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetVectorParameterNames ``

## `` MaterialEditingLibrary:GetVectorParameterSource ``

Возвращает путь к ресурсу, в котором появился параметр, а также значения true / false, если он был найден
@param  Material        Материал или экземпляр материала, в котором требуется найти параметр
@param  ParameterName           Имя параметра
@param ParameterSource         Мягкая ссылка на объект ресурса, в котором появился параметр
@return Найден параметр в этом материале или нет

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` ParameterName `` | `` FName `` | const | — |
| `` ParameterSource `` | `` FSoftObjectPath `` | out | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:GetVectorParameterSource ``

## `` MaterialEditingLibrary:HasMaterialUsage ``

Проверить, включено ли определённое использование для поставленного материала (например, SkeletalMesh, ParticleSprite и т. д.)
@param  Material                        Материал, для которого проверяется использование
@param  Usage                           Тип использования, который необходимо проверить для этого материала

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` Usage `` | `` TEnumAsByte<EMaterialUsage> `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:HasMaterialUsage ``

## `` MaterialEditingLibrary:HasMaterialUsageOverride ``

Проверять, содержит ли предоставленный экземпляр материала переопределение для конкретного использования
@param  MaterialInstance        Экземпляр материала, в котором проверяется наличие переопределения
@param  Usage                           Вид использования, проверяемый для этого материала

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialInstance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` Usage `` | `` TEnumAsByte<EMaterialUsage> `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:HasMaterialUsageOverride ``

## `` MaterialEditingLibrary:IsMaterialInstanceParameterOverridden ``

Проверить, переопределён ли параметр в этом экземпляре материала.
@param Instance Экземпляр материала для запроса
@param ParameterName Название параметра
@param Association Тип ассоциации параметра
@return true, если параметр переопределён в этом экземпляре; иначе false

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Association `` | `` TEnumAsByte<EMaterialParameterAssociation> `` | — | `` GlobalParameter `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:IsMaterialInstanceParameterOverridden ``

## `` MaterialEditingLibrary:LayoutMaterialExpressions ``

Располагает выражения в формате табличной разметки

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:LayoutMaterialExpressions ``

## `` MaterialEditingLibrary:LayoutMaterialFunctionExpressions ``

Располагает выражения в формате табличной разметки

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialFunction `` | `` UMaterialFunction* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:LayoutMaterialFunctionExpressions ``

## `` MaterialEditingLibrary:ListShaders ``

Возвращает список всех шейдеров, содержащихся в этом материале.

Результат — `` TArray<FDebugShaderInfo> ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:ListShaders ``

## `` MaterialEditingLibrary:RecompileMaterial ``

Запустить повторную компиляцию материала. Чтобы изменения сохранились, процедуру необходимо выполнить после внесения изменений в граф.
@return Любые сообщения об ошибках компилятора, созданные во время компиляции. Пусто, если компиляция прошла успешно.

Результат — `` TArray<FString> ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:RecompileMaterial ``

## `` MaterialEditingLibrary:RefreshMaterialEditor ``

Обновить предпросмотр открытого редактора материалов из его исходного ресурса. Вызвать после редактирования с помощью сценария,
чтобы редактор отразил изменение. Если ресурс не открыт в редакторе, ничего не происходит. Отменяет все
изменения, внесённые в редакторе, которые ещё не были применены к ресурсу.
@param  Material        Материал, открытый редактор которого должен быть обновлён.

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:RefreshMaterialEditor ``

## `` MaterialEditingLibrary:RefreshMaterialFunctionEditor ``

Обновить предпросмотр открытого редактора функции материала из его исходного ресурса. Та же семантика, что и у
RefreshMaterialEditor.
@param  MaterialFunction        MaterialFunction, открытый редактор которой необходимо обновить.

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialFunction `` | `` UMaterialFunction* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:RefreshMaterialFunctionEditor ``

## `` MaterialEditingLibrary:RefreshMaterialInstanceEditor ``

Обновить представления параметров и наследования открытого редактора экземпляра материала. Вызвать после
редактирования с помощью сценария, чтобы редактор отразил изменение. Если экземпляр не открыт в редакторе,
никакие операции не выполняются.
@param  Instance        Экземпляр материала, открытый редактор которого должен быть обновлён.

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:RefreshMaterialInstanceEditor ``

## `` MaterialEditingLibrary:RenameMaterialFunctionParameterGroup ``

Переименовывает группу параметров материала в указанной функции материала.

Эта функция позволяет переименовать существующую группу параметров в функции материала.
Перебирает все параметры в функции материала, находит те, которые относятся
к группе `OldGroupName` и переносит их в группу `NewGroupName`.
  Эта функция действует только на параметры, относящиеся к указанной группе.
Чтобы удалить группы из параметров, для названия новой группы может быть выбрано "Нет".  Если в материале
нет OldGroupName, функция возвращает значение false.   Если
NewGroupName уже существует, параметры будут объединены в существующей группе.

@param MaterialFunction      Ресурс функции материала, в котором находится группа параметров.
@param OldGroupName          Текущее название переименовываемой группы параметров.
@param NewGroupName          Новое название, присваиваемое группе параметров.

@return true, если операции переименования выполнена успешно, в противном случае — false.

@see RenameMaterialParameterGroup

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialFunction `` | `` UMaterialFunctionInterface* `` | — | — |
| `` OldGroupName `` | `` FName `` | const | — |
| `` NewGroupName `` | `` FName `` | const | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:RenameMaterialFunctionParameterGroup ``

## `` MaterialEditingLibrary:RenameMaterialParameterGroup ``

Переименовывает группу параметров материала в указанном материале.

Эта позволяет переименовать существующую группу параметров в материале.
Перебирает все параметры в материале, находит те, которые относятся
к группе `OldGroupName` и переносит их в группу `NewGroupName`.
  Эта функция действует только на параметры, относящиеся к указанной группе.
Чтобы удалить группы из параметров, для названия новой группы может быть выбрано "Нет".  Если в материале
нет OldGroupName, функция возвращает значение false.   Если
NewGroupName уже существует, параметры будут объединены в существующей группе.

@param Material       Ресурс материала, в котором находится группа параметров.
@param OldGroupName   Текущее название переименовываемой группы параметров.
@param NewGroupName   Новое название, присваиваемое группе параметров.

@return true, если операции переименования выполнена успешно, в противном случае — false.

@see RenameMaterialFunctionParameterGroup

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |
| `` OldGroupName `` | `` FName `` | const | — |
| `` NewGroupName `` | `` FName `` | const | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:RenameMaterialParameterGroup ``

## `` MaterialEditingLibrary:SetBaseMaterialUsage ``

Включить или отключить конкретное использование для предоставляемого материала
@param  Material                        Материал, для которого изменяется использование
@param  Usage                           Тип использования
@param  bValue                          Включать использование или нет

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |
| `` Usage `` | `` TEnumAsByte<EMaterialUsage> `` | — | — |
| `` bValue `` | `` bool `` | — | `` true `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:SetBaseMaterialUsage ``

## `` MaterialEditingLibrary:SetMaterialInstanceParameterOverride ``

Установить, включено ли переопределение параметра в этом экземпляре материала.
@param Instance                Экземпляр материала для изменения
@param ParameterName   Название параметра
@param bOverride               Переопределять параметр или нет
@param Association             Тип ассоциации параметра
@return Результат завершения операции (false, если Instance имеет значение null, либо параметр не найден)

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` bOverride `` | `` bool `` | — | — |
| `` Association `` | `` TEnumAsByte<EMaterialParameterAssociation> `` | — | `` GlobalParameter `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:SetMaterialInstanceParameterOverride ``

## `` MaterialEditingLibrary:SetMaterialInstanceParent ``

Задать родительский материал или экземпляр материала для использования с этим экземпляром материала

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` NewParent `` | `` UMaterialInterface* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:SetMaterialInstanceParent ``

## `` MaterialEditingLibrary:SetMaterialInstanceRuntimeVirtualTextureParameterValue ``

Установить значение параметра текстуры для экземпляра материала

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` URuntimeVirtualTexture* `` | — | — |
| `` Association `` | `` TEnumAsByte<EMaterialParameterAssociation> `` | — | `` GlobalParameter `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:SetMaterialInstanceRuntimeVirtualTextureParameterValue ``

## `` MaterialEditingLibrary:SetMaterialInstanceScalarParameterValue ``

Установить скалярное (с плавающей запятой) значение параметра для экземпляра материала

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` float `` | — | — |
| `` Association `` | `` TEnumAsByte<EMaterialParameterAssociation> `` | — | `` GlobalParameter `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:SetMaterialInstanceScalarParameterValue ``

## `` MaterialEditingLibrary:SetMaterialInstanceSparseVolumeTextureParameterValue ``

Установить значение параметра текстуры для экземпляра материала

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` USparseVolumeTexture* `` | — | — |
| `` Association `` | `` TEnumAsByte<EMaterialParameterAssociation> `` | — | `` GlobalParameter `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:SetMaterialInstanceSparseVolumeTextureParameterValue ``

## `` MaterialEditingLibrary:SetMaterialInstanceStaticSwitchParameterValue ``

Установить значение параметра статичного переключателя для экземпляра материала

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` bool `` | — | — |
| `` Association `` | `` TEnumAsByte<EMaterialParameterAssociation> `` | — | `` GlobalParameter `` |
| `` bUpdateMaterialInstance `` | `` bool `` | — | `` true `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:SetMaterialInstanceStaticSwitchParameterValue ``

## `` MaterialEditingLibrary:SetMaterialInstanceTextureParameterValue ``

Установить значение параметра текстуры для экземпляра материала

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` UTexture* `` | — | — |
| `` Association `` | `` TEnumAsByte<EMaterialParameterAssociation> `` | — | `` GlobalParameter `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:SetMaterialInstanceTextureParameterValue ``

## `` MaterialEditingLibrary:SetMaterialInstanceVectorParameterValue ``

Установить значение векторного параметра для экземпляра материала

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` FLinearColor `` | — | — |
| `` Association `` | `` TEnumAsByte<EMaterialParameterAssociation> `` | — | `` GlobalParameter `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:SetMaterialInstanceVectorParameterValue ``

## `` MaterialEditingLibrary:SetMaterialUsage ``

Разрешить заданное использование указанного материала (например, SkeletalMesh, ParticleSprite и т. д.)
@param  Material                        Материал, для которого меняется использование
@param  Usage                           Новый тип использования, разрешённый для этого материала
@param  bNeedsRecompile         Указывает, должен ли материал перекомпилироваться после этого изменения

Результат — `` bool ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterial* `` | — | — |
| `` Usage `` | `` TEnumAsByte<EMaterialUsage> `` | — | — |
| `` bNeedsRecompile `` | `` bool `` | out | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:SetMaterialUsage ``

## `` MaterialEditingLibrary:SetMaterialUsageOverride ``

Задать переопределение использования материала для предоставляемого экземпляра материала
@param  MaterialInstance        Экземпляр материала, для которого изменяется использование
@param  Usage                           Тип использования
@param  bOverride                       Включить переопределение или нет (при выборе false устанавливается настройка по умолчанию "Родительский элемент")
@param  bValue                          Включать использование или нет (только если для bOverride установлено значение true)

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialInstance `` | `` UMaterialInstanceConstant* `` | — | — |
| `` Usage `` | `` TEnumAsByte<EMaterialUsage> `` | — | — |
| `` bOverride `` | `` bool `` | — | `` true `` |
| `` bValue `` | `` bool `` | — | `` true `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:SetMaterialUsageOverride ``

## `` MaterialEditingLibrary:UpdateMaterialFunction ``

Обновить функцию материала после внесения изменений.
Перекомпилирует все материалы, в которых используется предоставленная функция материала.

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialFunction `` | `` UMaterialFunctionInterface* `` | — | — |
| `` PreviewMaterial `` | `` UMaterial* `` | — | `` None `` |

`` /Script/MaterialEditor.MaterialEditingLibrary:UpdateMaterialFunction ``

## `` MaterialEditingLibrary:UpdateMaterialInstance ``

Вызывается после внесения изменений в экземпляр материала для перекомпиляции шейдеров и т.д.

Результат — `` void ``.

Категория — MaterialEditing.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UMaterialInstanceConstant* `` | — | — |

`` /Script/MaterialEditor.MaterialEditingLibrary:UpdateMaterialInstance ``

