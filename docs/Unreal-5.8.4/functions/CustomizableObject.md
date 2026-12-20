# CustomizableObject

[Все модули](README.md)

## `` BakeOperationCompletedDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BakeOperationOutput `` | `` FCustomizableObjectInstanceBakeOutput `` | const | — |

`` /Script/CustomizableObject.BakeOperationCompletedDelegate__DelegateSignature ``

## `` CompileDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Params `` | `` FCompileCallbackParams `` | out, reference, const | — |

`` /Script/CustomizableObject.CompileDelegate__DelegateSignature ``

## `` CustomizableObject:Compile ``

Компилировать настраиваемый объект

Результат — `` void ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Params `` | `` FCompileParams `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObject:Compile ``

## `` CustomizableObject:ContainsEnumParameterValue ``

Возвращает true, если параметр типа enum содержит это значение как возможный вариант.

Результат — `` bool ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |
| `` Value `` | `` FString `` | const | — |

`` /Script/CustomizableObject.CustomizableObject:ContainsEnumParameterValue ``

## `` CustomizableObject:ContainsParameter ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:ContainsParameter ``

## `` CustomizableObject:CreateInstance ``

Создать новый экземпляр этого объекта. Параметры экземпляра будут инициализированы значениями объекта по умолчанию.

Результат — `` UCustomizableObjectInstance* ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/CustomizableObject.CustomizableObject:CreateInstance ``

## `` CustomizableObject:GetBoolParameterDefaultValue ``

Получить значение параметра по умолчанию (логический тип).
@param ParameterName Название логического параметра, для которого нужно получить значение по умолчанию.
@return Возвращает название по умолчанию для заданного параметра.

Результат — `` bool ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetBoolParameterDefaultValue ``

## `` CustomizableObject:GetColorParameterDefaultValue ``

Получить значение по умолчанию параметра типа "Цвет".
@param ParameterName Название параметра цвета, для которого нужно получить значение по умолчанию.
@return Возвращает название по умолчанию для заданного параметра.

Результат — `` FLinearColor ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetColorParameterDefaultValue ``

## `` CustomizableObject:GetComponentCount ``

Получить количество компонентов в этом настраиваемом объекте.

Результат — `` int32 ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObject:GetComponentCount ``

## `` CustomizableObject:GetComponentMeshReferenceSkeletalMesh ``

НЕ ПОДДЕРЖИВАЕТСЯ: взамен используйте GetSkeletalMeshComponentReferenceSkeletalMesh.

Результат — `` USkeletalMesh* ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObject:GetComponentMeshReferenceSkeletalMesh ``

## `` CustomizableObject:GetComponentName ``

Возвратить имя компонента.
@param ComponentIndex [0 - GetComponentCount). Индекс может не представлять один и тот же компонент в разных прогонах. Для их идентификации используйте название.
@return Возвращает NAME_None, если компонент не существует.

Результат — `` FName ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ComponentIndex `` | `` int32 `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetComponentName ``

## `` CustomizableObject:GetEnumParameterDefaultValue ``

Получить значение по умолчанию параметра целочисленного типа.
@param ParameterName Название целочисленного параметра, для которого нужно получить значение по умолчанию.
@return Возвращает название по умолчанию для заданного параметра.

Результат — `` int32 ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetEnumParameterDefaultValue ``

## `` CustomizableObject:GetEnumParameterGroupType ``

Возвращает тип группы данного целочисленного параметра

Результат — `` ECustomizableObjectGroupType ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetEnumParameterGroupType ``

## `` CustomizableObject:GetEnumParameterNumValues ``

Если заданный параметр является параметром enum целочисленного типа, вернуть количество возможных значений параметра enum. В противном случае вернуть 0.

Результат — `` int32 ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetEnumParameterNumValues ``

## `` CustomizableObject:GetEnumParameterValue ``

Получает название значения в положении ValueIndex в списке доступных значений для целочисленного параметра.

Результат — `` FString ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |
| `` ValueIndex `` | `` int32 `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetEnumParameterValue ``

## `` CustomizableObject:GetEnumParameterValueDataTable ``

Вернуть DataTables, используемые заданным параметром и его значением (при наличии).

Результат — `` TArray<TSoftObjectPtr<UDataTable> > ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` Value `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetEnumParameterValueDataTable ``

## `` CustomizableObject:GetEnumParameterValueUIMetadata ``

Вернуть метаданные, связанные с заданным значением параметра enum.

Результат — `` FMutableParamUIMetadata ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` OptionName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetEnumParameterValueUIMetadata ``

## `` CustomizableObject:GetFloatParameterDefaultValue ``

Получить значение по умолчанию параметра с плавающей запятой.
@param ParameterName Название параметра с плавающей запятой, для которого нужно получить значение по умолчанию.
@return Возвращает название по умолчанию для заданного параметра.

Результат — `` float ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetFloatParameterDefaultValue ``

## `` CustomizableObject:GetMaterialParameterDefaultValue ``

Получить значение по умолчанию параметра типа "Материал".
@param ParameterName Название параметра материала, предоставляющего значение по умолчанию.

Результат — `` UMaterialInterface* ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetMaterialParameterDefaultValue ``

## `` CustomizableObject:GetParameterCount ``

Получить количество параметров, доступных в экземплярах этого объекта.

Результат — `` int32 ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObject:GetParameterCount ``

## `` CustomizableObject:GetParameterName ``

TODO >5.6 переименовать в GetParameterType (с указателем перенаправления). Название -> ParameterName (создать указатель перенаправления)

Результат — `` FString ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamIndex `` | `` int32 `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetParameterName ``

## `` CustomizableObject:GetParameterTypeByName ``

Получить тип параметра по его названию.

Результат — `` EMutableParameterType ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetParameterTypeByName ``

## `` CustomizableObject:GetParameterUIMetadata ``

Вернуть метаданные, связанные с параметром.

Результат — `` FMutableParamUIMetadata ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetParameterUIMetadata ``

## `` CustomizableObject:GetProjectorParameterDefaultValue ``

Получить значение по умолчанию для проектора с указанным названием
@param ParameterName Название параметра, для которого нужно получить значение по умолчанию.
@return Структура данных, содержащая все данные по умолчанию для целевого параметра проектора.

Результат — `` FCustomizableObjectProjector ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetProjectorParameterDefaultValue ``

## `` CustomizableObject:GetSkeletalMeshComponentReferenceSkeletalMesh ``

Возвращает опорную скелетную сетку по имени компонента сетки.

Результат — `` USkeletalMesh* ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ComponentName `` | `` FName `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObject:GetSkeletalMeshComponentReferenceSkeletalMesh ``

## `` CustomizableObject:GetSkeletalMeshParameterDefaultValue ``

Получить значение по умолчанию параметра типа "Скелетная сетка".
@param ParameterName Название параметра сетки, для которого нужно получить значение по умолчанию.

Результат — `` USkeletalMesh* ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetSkeletalMeshParameterDefaultValue ``

## `` CustomizableObject:GetStateCount ``

Вернуть количество состояний объекта, определённых в CustomizableObject.

Результат — `` int32 ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObject:GetStateCount ``

## `` CustomizableObject:GetStateName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FString ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StateIndex `` | `` int32 `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetStateName ``

## `` CustomizableObject:GetStateParameterCount ``

Вернуть количество параметров, которые можно редактировать в среде выполнения для определённого состояния.

Результат — `` int32 ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StateName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetStateParameterCount ``

## `` CustomizableObject:GetStateParameterName ``

Вернуть название одного из параметров среды выполнения для определённого состояния по его индексу (от 0 до GetStateParameterCount – 1).

Результат — `` FString ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StateName `` | `` FString `` | — | — |
| `` ParameterIndex `` | `` int32 `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetStateParameterName ``

## `` CustomizableObject:GetStateUIMetadata ``

Вернуть метаданные, связанные с состоянием.

Результат — `` FMutableStateUIMetadata ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StateName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetStateUIMetadata ``

## `` CustomizableObject:GetTextureParameterDefaultValue ``

Получить значение по умолчанию параметра типа "Текстура".
@param InParameterName Название параметра текстуры, для которого нужно получить значение по умолчанию.

Результат — `` UTexture* ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetTextureParameterDefaultValue ``

## `` CustomizableObject:GetTransformParameterDefaultValue ``

Получить значение по умолчанию параметра типа "Преобразование".
@param ParameterName Название параметра преобразования, для которого нужно получить значение по умолчанию.
@return Значение по умолчанию названия заданного параметра.

Результат — `` FTransform ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetTransformParameterDefaultValue ``

## `` CustomizableObject:GetVectorParameterDefaultValue ``

Получить значение по умолчанию для параметра векторного типа.
@param ParameterName Название векторного параметра, для которого получается значение по умолчанию.
@return Возвращает название заданного параметра по умолчанию.

Результат — `` FVector4f ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:GetVectorParameterDefaultValue ``

## `` CustomizableObject:IsChildObject ``

Возвращает true, если этот настраиваемый объект имеет ссылки на родительский настраиваемый объект. Только для корневых настраиваемых объектов возвращается false.

Результат — `` bool ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, EditorOnly, Const.

`` /Script/CustomizableObject.CustomizableObject:IsChildObject ``

## `` CustomizableObject:IsCompiled ``

Проверить, был ли скомпилирован ресурс CustomizableObject. В упакованной игре всегда будет устанавливаться значение true, но в редакторе может быть значение false.
Может вернуть значение false, если настраиваемый объект ещё загружается.

Результат — `` bool ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObject:IsCompiled ``

## `` CustomizableObject:IsLoading ``

Возвращает значение true, если настраиваемый объект ещё загружается. На загрузку настраиваемого объекта может потребоваться несколько кадров.

Результат — `` bool ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObject:IsLoading ``

## `` CustomizableObject:IsParameterMultidimensional ``

Возвращает значение true, если параметр с предоставленным индексом является многомерным.
@param InParameterName Имя параметра для проверки.
@return Возвращает значение true, если параметр является многомерным, и false в противном случае.

Результат — `` bool ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObject:IsParameterMultidimensional ``

## `` CustomizableObjectInstance:AddValueToFloatRange ``

Увеличивает диапазон значений с плавающей запятой с ParamName, возвращает индекс нового значения с плавающей запятой, в противном случае возвращает –1.
Добавленное значение инициализируется с использованием 0.5f и является последним в диапазоне.

Результат — `` int32 ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:AddValueToFloatRange ``

## `` CustomizableObjectInstance:AddValueToIntRange ``

Увеличивает диапазон целочисленных значений с ParamName и возвращает индекс нового целочисленного значения, в противном случае возвращает –1.
Добавленное значение инициализируется с первым целочисленным вариантом и является последним в диапазоне.

Результат — `` int32 ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:AddValueToIntRange ``

## `` CustomizableObjectInstance:AddValueToProjectorRange ``

Увеличивает диапазон значений проектора с ParamName, возвращает индекс нового значения проектора, в противном случае возвращает –1.
Добавленное значение инициализируется с проектором по умолчанию, настроенным в редакторе, и является последним в диапазоне.

Результат — `` int32 ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:AddValueToProjectorRange ``

## `` CustomizableObjectInstance:Bake ``

Асинхронно прописывает источники экземпляров. Привязать себя к обратному вызову в InBakingConfiguration, чтобы получить уведомление в случае шибки
@param InBakingConfiguration Конфигурация, используемая для операции прописывания

Результат — `` void ``.

Категория — CustomizableObjectInstanceBaking.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBakingConfiguration `` | `` FBakingConfiguration `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:Bake ``

## `` CustomizableObjectInstance:Clone ``

Клонирует экземпляр, создавая новый идентичный временный экземпляр.

Результат — `` UCustomizableObjectInstance* ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/CustomizableObject.CustomizableObjectInstance:Clone ``

## `` CustomizableObjectInstance:CloneStatic ``

Клонирует экземпляр, создавая новый идентичный статичный экземпляр с данным внешним элементом.

Результат — `` UCustomizableObjectInstance* ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Outer `` | `` UObject* `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:CloneStatic ``

## `` CustomizableObjectInstance:ContainsBoolParameter ``

Возвращает true, если логический параметр существует.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:ContainsBoolParameter ``

## `` CustomizableObjectInstance:ContainsColorParameter ``

Возвращает true, если существует параметр цвета.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:ContainsColorParameter ``

## `` CustomizableObjectInstance:ContainsEnumParameter ``

Возвращает true, если целый параметр существует.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:ContainsEnumParameter ``

## `` CustomizableObjectInstance:ContainsExternalTypeParameter ``

Возвращает true, если существует параметр внешнего типа.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:ContainsExternalTypeParameter ``

## `` CustomizableObjectInstance:ContainsFloatParameter ``

Возвращает true, если параметр с плавающей запятой существует.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:ContainsFloatParameter ``

## `` CustomizableObjectInstance:ContainsIntParameter ``

НЕ ПОДДЕРЖИВАЕТСЯ. Вместо него следует использовать ContainsEnumParameter.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:ContainsIntParameter ``

## `` CustomizableObjectInstance:ContainsMaterialParameter ``

Возвращает true, если параметр материала существует.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:ContainsMaterialParameter ``

## `` CustomizableObjectInstance:ContainsProjectorParameter ``

Возвращает true, если параметр проектора существует.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:ContainsProjectorParameter ``

## `` CustomizableObjectInstance:ContainsSkeletalMeshParameter ``

Возвращает true, если параметр скелетной сетки существует.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:ContainsSkeletalMeshParameter ``

## `` CustomizableObjectInstance:ContainsTextureParameter ``

Возвращает true, если параметр текстуры существует.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:ContainsTextureParameter ``

## `` CustomizableObjectInstance:ContainsTransformParameter ``

Возвращает true, если параметр преобразования существует.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:ContainsTransformParameter ``

## `` CustomizableObjectInstance:ContainsVectorParameter ``

Возвращает true, если параметр вектора существует.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParameterName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:ContainsVectorParameter ``

## `` CustomizableObjectInstance:CopyParametersFromInstance ``

Копировать параметры из заданного экземпляра.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UCustomizableObjectInstance* `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:CopyParametersFromInstance ``

## `` CustomizableObjectInstance:ForEachComponentAnimInstance ``

Выполнить делегат для каждого экземпляра анимации, задействованного в этом экземпляре настраиваемого объекта.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ComponentName `` | `` FName `` | — | — |
| `` Delegate `` | `` FEachComponentAnimInstanceClassDelegate `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:ForEachComponentAnimInstance ``

## `` CustomizableObjectInstance:GetAnimBP ``

Возвращает схему анимации для компонента параметра и ячейки, собранных из всех сеток, составляющих этот экземпляр.

Результат — `` TSubclassOf<UAnimInstance> ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ComponentName `` | `` FName `` | — | — |
| `` Slot `` | `` FName `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetAnimBP ``

## `` CustomizableObjectInstance:GetAnimationGameplayTags ``

Возвращает список тегов для этого экземпляра.

Результат — `` FGameplayTagContainer ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectInstance:GetAnimationGameplayTags ``

## `` CustomizableObjectInstance:GetBoolParameterSelectedOption ``

Получает логическое значение логического параметра с названием "BoolParamName".

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoolParamName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetBoolParameterSelectedOption ``

## `` CustomizableObjectInstance:GetBuildParameterRelevancy ``

Возвращает значение true, если актуальность параметра будет обновлена при генерации этого экземпляра.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectInstance:GetBuildParameterRelevancy ``

## `` CustomizableObjectInstance:GetColorParameterSelectedOption ``

Получает значение параметра цвета с названием ColorParamName.

Результат — `` FLinearColor ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ColorParamName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetColorParameterSelectedOption ``

## `` CustomizableObjectInstance:GetComponentMeshSkeletalMesh ``

НЕ ПОДДЕРЖИВАЕТСЯ: используйте GetSkeletalMeshComponentSkeletalMesh

Результат — `` USkeletalMesh* ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ComponentName `` | `` FName `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetComponentMeshSkeletalMesh ``

## `` CustomizableObjectInstance:GetComponentNames ``

Возвращает список имён компонентов, созданных для этого экземпляра.
Это имеет значение только тогда, когда экземпляр полностью создан.

Результат — `` TArray<FName> ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectInstance:GetComponentNames ``

## `` CustomizableObjectInstance:GetCurrentState ``

Вернуть название текущего состояния CustomizableObject, в котором находится данный экземпляр.

Результат — `` FString ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectInstance:GetCurrentState ``

## `` CustomizableObjectInstance:GetCustomizableObject ``

Получить CustomizableObject, экземпляром которого является этот объект.

Результат — `` UCustomizableObject* ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectInstance:GetCustomizableObject ``

## `` CustomizableObjectInstance:GetEnumParameterSelectedOption ``

Возвращает название значения, установленного в данный момент для заданного параметра.

Результат — `` FString ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetEnumParameterSelectedOption ``

## `` CustomizableObjectInstance:GetExternalTypeParameterSelectedOption ``

Получает значение параметра внешнего типа с именем "ExternalTypeParamName".

Результат — `` FInstancedStruct ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ExternalTypeParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetExternalTypeParameterSelectedOption ``

## `` CustomizableObjectInstance:GetFloatParameterSelectedOption ``

Получает значение параметра с плавающей запятой с названием FloatParamName.

Результат — `` float ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FloatParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetFloatParameterSelectedOption ``

## `` CustomizableObjectInstance:GetFloatValueRange ``

Для многомерных параметров возвращает количество измерений, поддерживаемых заданным параметром с плавающей запятой.

Результат — `` int32 ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetFloatValueRange ``

## `` CustomizableObjectInstance:GetIntParameterSelectedOption ``

НЕ ПОДДЕРЖИВАЕТСЯ. Взамен следует использовать GetEnumParameterSelectedOption.

Результат — `` FString ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetIntParameterSelectedOption ``

## `` CustomizableObjectInstance:GetIntValueRange ``

Для многомерных параметров вернуть количество измерений, поддерживаемых заданным целочисленным параметром.

Результат — `` int32 ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetIntValueRange ``

## `` CustomizableObjectInstance:GetMaterialParameterSelectedOption ``

Получает значение параметра материала с названием "MaterialParamName".

Результат — `` UMaterialInterface* ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetMaterialParameterSelectedOption ``

## `` CustomizableObjectInstance:GetMergedAssetUserData ``

Возвращает AssetUserData, полученные из всех составляющих частей сетки во время последнего обновления.
Требует, чтобы при компиляции в CustomizableObject было задано значение bEnableAssetUserDataMerge = true.

Результат — `` TSet<UAssetUserData*> ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ComponentName `` | `` FName `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetMergedAssetUserData ``

## `` CustomizableObjectInstance:GetProjectorAngle ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetProjectorAngle ``

## `` CustomizableObjectInstance:GetProjectorDirection ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetProjectorDirection ``

## `` CustomizableObjectInstance:GetProjectorParameterSelectedOption ``

Получить текущий проектор для параметра с заданным названием.

Результат — `` FCustomizableObjectProjector ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetProjectorParameterSelectedOption ``

## `` CustomizableObjectInstance:GetProjectorParameterType ``

В метаданных движка назначение этой функции не описано.

Результат — `` ECustomizableObjectProjectorType ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetProjectorParameterType ``

## `` CustomizableObjectInstance:GetProjectorPosition ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetProjectorPosition ``

## `` CustomizableObjectInstance:GetProjectorScale ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetProjectorScale ``

## `` CustomizableObjectInstance:GetProjectorUp ``

В метаданных движка назначение этой функции не описано.

Результат — `` FVector ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetProjectorUp ``

## `` CustomizableObjectInstance:GetProjectorValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProjectorParamName `` | `` FString `` | — | — |
| `` OutPos `` | `` FVector `` | out | — |
| `` OutDirection `` | `` FVector `` | out | — |
| `` OutUp `` | `` FVector `` | out | — |
| `` OutScale `` | `` FVector `` | out | — |
| `` OutAngle `` | `` float `` | out | — |
| `` OutType `` | `` ECustomizableObjectProjectorType `` | out | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetProjectorValue ``

## `` CustomizableObjectInstance:GetProjectorValueRange ``

Для многомерных параметров вернуть количество измерений, поддерживаемых заданным параметром проектора.

Результат — `` int32 ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetProjectorValueRange ``

## `` CustomizableObjectInstance:GetSkeletalMeshComponentOverrideMaterials ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<UMaterialInterface*> ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ComponentName `` | `` FName `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetSkeletalMeshComponentOverrideMaterials ``

## `` CustomizableObjectInstance:GetSkeletalMeshComponentSkeletalMesh ``

Возвращает сгенерированную скелетную сетку по имени компонента сетки.

Результат — `` USkeletalMesh* ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ComponentName `` | `` FName `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetSkeletalMeshComponentSkeletalMesh ``

## `` CustomizableObjectInstance:GetSkeletalMeshParameterSelectedOption ``

Получает значение параметра скелетной сетки с названием "SkeletalMeshParamName".

Результат — `` USkeletalMesh* ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetSkeletalMeshParameterSelectedOption ``

## `` CustomizableObjectInstance:GetTextureParameterSelectedOption ``

Получает значение параметра текстуры с названием "TextureParamName".

Результат — `` UTexture* ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TextureParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetTextureParameterSelectedOption ``

## `` CustomizableObjectInstance:GetTextureValueRange ``

Для многомерных параметров: вернуть количество измерений, поддерживаемых заданным параметром текстуры.

Результат — `` int32 ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetTextureValueRange ``

## `` CustomizableObjectInstance:GetTransformParameterSelectedOption ``

Получает значение параметра преобразования с названием TransformParamName.

Результат — `` FTransform ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TransformParamName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetTransformParameterSelectedOption ``

## `` CustomizableObjectInstance:GetVectorParameterSelectedOption ``

Получает значение вектора эффект игрового процессавекторного параметра с именем "VectorParamName".

Результат — `` FVector4f ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorParamName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:GetVectorParameterSelectedOption ``

## `` CustomizableObjectInstance:HasAnyParameters ``

Вернуть значение true, если экземпляр содержит любые параметры.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectInstance:HasAnyParameters ``

## `` CustomizableObjectInstance:HasAnySkeletalMesh ``

Возвращает значение true, если для любого компонента данного экземпляра была создана скелетная сетка.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectInstance:HasAnySkeletalMesh ``

## `` CustomizableObjectInstance:IsParameterDirty ``

Вернуть true, если параметр был изменён, но экземпляр ещё не обновился.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:IsParameterDirty ``

## `` CustomizableObjectInstance:IsParameterRelevant ``

Вернуть true, если заданный параметр оказывает влияние на текущее состояние объекта, учитывая значения других параметров.

Результат — `` bool ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:IsParameterRelevant ``

## `` CustomizableObjectInstance:MultilayerProjectorCreateLayer ``

См. FMultilayerProjector::CreateLayer.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProjectorParamName `` | `` FName `` | out, reference, const | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:MultilayerProjectorCreateLayer ``

## `` CustomizableObjectInstance:MultilayerProjectorGetLayer ``

См. FMultilayerProjector::GetLayer.

Результат — `` FMultilayerProjectorLayer ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProjectorParamName `` | `` FName `` | out, reference, const | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:MultilayerProjectorGetLayer ``

## `` CustomizableObjectInstance:MultilayerProjectorNumLayers ``

См. FMultilayerProjector::NumLayers.

Результат — `` int32 ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProjectorParamName `` | `` FName `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:MultilayerProjectorNumLayers ``

## `` CustomizableObjectInstance:MultilayerProjectorRemoveLayerAt ``

См. FMultilayerProjector::RemoveLayerAt.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProjectorParamName `` | `` FName `` | out, reference, const | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:MultilayerProjectorRemoveLayerAt ``

## `` CustomizableObjectInstance:MultilayerProjectorUpdateLayer ``

См. FMultilayerProjector::UpdateLayer.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProjectorParamName `` | `` FName `` | out, reference, const | — |
| `` Index `` | `` int32 `` | — | — |
| `` Layer `` | `` FMultilayerProjectorLayer `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:MultilayerProjectorUpdateLayer ``

## `` CustomizableObjectInstance:RemoveValueFromFloatRange ``

Удаляет элемент FRangeIndex из диапазона значений типа float параметра ParamName. Если RangeValue равен –1, удаляется последнее из диапазона значений типа float.
              Возвращает индекс последнего допустимого значения типа float; –1, если больше нет значений.

Результат — `` int32 ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:RemoveValueFromFloatRange ``

## `` CustomizableObjectInstance:RemoveValueFromIntRange ``

Удаляет элемент FRangeIndex из диапазона значений типа int параметра ParamName. Если RangeValue равен –1, удаляется последнее из диапазона значений типа int.
              Возвращает индекс последнего допустимого значения типа int; –1, если больше нет значений.

Результат — `` int32 ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:RemoveValueFromIntRange ``

## `` CustomizableObjectInstance:RemoveValueFromProjectorRange ``

Удаляет элемент FRangeIndex из диапазона значений типа projector параметра ParamName. Если RangeValue равен –1, удаляется последнее из диапазона значений типа projector.
              Возвращает индекс последнего допустимого значения типа projector; –1, если больше нет значений.

Результат — `` int32 ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:RemoveValueFromProjectorRange ``

## `` CustomizableObjectInstance:SetBoolParameterSelectedOption ``

Задаёт логическое значение BoolValue логического параметра с названием BoolParamName.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoolParamName `` | `` FString `` | — | — |
| `` BoolValue `` | `` bool `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetBoolParameterSelectedOption ``

## `` CustomizableObjectInstance:SetBuildParameterRelevancy ``

Задать флаг, управляющий обновлением актуальности параметра при генерации этого экземпляра.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` bool `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetBuildParameterRelevancy ``

## `` CustomizableObjectInstance:SetColorParameterSelectedOption ``

Устанавливает значение цвета ColorValue параметра цвета с индексом ColorParamIndex.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ColorParamName `` | `` FString `` | — | — |
| `` ColorValue `` | `` FLinearColor `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetColorParameterSelectedOption ``

## `` CustomizableObjectInstance:SetCurrentState ``

Установить состояние CustomizableObject, в котором будет сгенерирован этот экземпляр.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StateName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetCurrentState ``

## `` CustomizableObjectInstance:SetDefaultValue ``

Устанавливает параметр на значения по умолчанию

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetDefaultValue ``

## `` CustomizableObjectInstance:SetDefaultValues ``

Установить все параметры на значения по умолчанию.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/CustomizableObject.CustomizableObjectInstance:SetDefaultValues ``

## `` CustomizableObjectInstance:SetEnumParameterSelectedOption ``

Установить значение выбранной в данный момент настройки для заданного параметра по названию параметра и настройки.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` SelectedOptionName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetEnumParameterSelectedOption ``

## `` CustomizableObjectInstance:SetExternalTypeParameterSelectedOption ``

Задаёт значение внешнего типа "ExternalTypeValue" параметра внешнего типа с именем "ExternalTypeParamName".

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ExternalTypeParamName `` | `` FString `` | — | — |
| `` ExternalTypeValue `` | `` FInstancedStruct `` | out, reference, const | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetExternalTypeParameterSelectedOption ``

## `` CustomizableObjectInstance:SetFloatParameterSelectedOption ``

Устанавливает значение с плавающей запятой FloatValue для параметра с плавающей запятой, имеющего индекс FloatParamIndex.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FloatParamName `` | `` FString `` | — | — |
| `` FloatValue `` | `` float `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetFloatParameterSelectedOption ``

## `` CustomizableObjectInstance:SetIntParameterSelectedOption ``

НЕ ПОДДЕРЖИВАЕТСЯ. Взамен используйте SetEnumParameterSelectedOption.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParamName `` | `` FString `` | — | — |
| `` SelectedOptionName `` | `` FString `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetIntParameterSelectedOption ``

## `` CustomizableObjectInstance:SetKeepOwnershipOfGeneratedResources ``

Если true, сгенерированными ресурсами будет управлять Mutable. Другими словами, Mutable может при необходимости их изменить или повторно использовать для поддержания производительности.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnabled `` | `` bool `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetKeepOwnershipOfGeneratedResources ``

## `` CustomizableObjectInstance:SetMaterialParameterSelectedOption ``

Задаёт значение материала MaterialParamName параметра материала с индексом MaterialParamName.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MaterialParamName `` | `` FString `` | — | — |
| `` MaterialValue `` | `` UMaterialInterface* `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetMaterialParameterSelectedOption ``

## `` CustomizableObjectInstance:SetObject ``

Установить CustomizableObject, из которого будет сгенерирован этот экземпляр.
Обычно нет необходимости вызывать этот метод, поскольку экземпляры уже созданы из CustomizableObject.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InObject `` | `` UCustomizableObject* `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetObject ``

## `` CustomizableObjectInstance:SetProjectorAngle ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProjectorParamName `` | `` FString `` | — | — |
| `` Angle `` | `` float `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetProjectorAngle ``

## `` CustomizableObjectInstance:SetProjectorDirection ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProjectorParamName `` | `` FString `` | — | — |
| `` Direction `` | `` FVector `` | out, reference, const | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetProjectorDirection ``

## `` CustomizableObjectInstance:SetProjectorParameterSelectedOption ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProjectorParamName `` | `` FString `` | — | — |
| `` ProjectorValue `` | `` FCustomizableObjectProjector `` | out, reference, const | — |
| `` RangeIndex `` | `` int32 `` | const | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetProjectorParameterSelectedOption ``

## `` CustomizableObjectInstance:SetProjectorPosition ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProjectorParamName `` | `` FString `` | — | — |
| `` Pos `` | `` FVector `` | out, reference, const | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetProjectorPosition ``

## `` CustomizableObjectInstance:SetProjectorScale ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProjectorParamName `` | `` FString `` | — | — |
| `` Scale `` | `` FVector `` | out, reference, const | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetProjectorScale ``

## `` CustomizableObjectInstance:SetProjectorUp ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProjectorParamName `` | `` FString `` | — | — |
| `` Up `` | `` FVector `` | out, reference, const | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetProjectorUp ``

## `` CustomizableObjectInstance:SetProjectorValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ProjectorParamName `` | `` FString `` | — | — |
| `` OutPos `` | `` FVector `` | out, reference, const | — |
| `` OutDirection `` | `` FVector `` | out, reference, const | — |
| `` OutUp `` | `` FVector `` | out, reference, const | — |
| `` OutScale `` | `` FVector `` | out, reference, const | — |
| `` OutAngle `` | `` float `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetProjectorValue ``

## `` CustomizableObjectInstance:SetRandomValues ``

Установить случайные значения параметров.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/CustomizableObject.CustomizableObjectInstance:SetRandomValues ``

## `` CustomizableObjectInstance:SetRandomValuesFromStream ``

Установить случайные значения параметров с помощью потока.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStream `` | `` FRandomStream `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetRandomValuesFromStream ``

## `` CustomizableObjectInstance:SetReplacePhysicsAssets ``

Включить замену физических ресурсов, чтобы созданные скелетные сетки содержали объединённые физические ресурсы частей скелетной сетки и эталонной сетки.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bReplaceEnabled `` | `` bool `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetReplacePhysicsAssets ``

## `` CustomizableObjectInstance:SetSkeletalMeshParameterSelectedOption ``

Задаёт значение скелетной сетки SkeletalMeshValue параметра скелетной сетки с индексом SkeletalMeshParamName.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshParamName `` | `` FString `` | — | — |
| `` SkeletalMeshValue `` | `` USkeletalMesh* `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetSkeletalMeshParameterSelectedOption ``

## `` CustomizableObjectInstance:SetTextureParameterSelectedOption ``

Устанавливает значение текстуры "TextureValue" для параметра текстуры с индексом "TextureParamIndex".

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TextureParamName `` | `` FString `` | — | — |
| `` TextureValue `` | `` UTexture* `` | — | — |
| `` RangeIndex `` | `` int32 `` | — | `` -1 `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetTextureParameterSelectedOption ``

## `` CustomizableObjectInstance:SetTransformParameterSelectedOption ``

Задаёт значение преобразования TransformValue параметра преобразования с названием TransformParamName.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TransformParamName `` | `` FString `` | — | — |
| `` TransformValue `` | `` FTransform `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetTransformParameterSelectedOption ``

## `` CustomizableObjectInstance:SetVectorParameterSelectedOption ``

Задаёт значение вектора VectorValue векторного параметра с именем VectorParamName.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VectorParamName `` | `` FString `` | — | — |
| `` VectorValue `` | `` FVector4f `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObjectInstance:SetVectorParameterSelectedOption ``

## `` CustomizableObjectInstance:UpdateSkeletalMeshAsync ``

Создать экземпляр с текущими параметрами и обновить все скелетные сетки компонентов асинхронно.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIgnoreCloseDist `` | `` bool `` | — | `` false `` |
| `` bForceHighPriority `` | `` bool `` | — | `` false `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:UpdateSkeletalMeshAsync ``

## `` CustomizableObjectInstance:UpdateSkeletalMeshAsyncResult ``

Создать экземпляр с текущими параметрами и обновить все скелетные сетки компонентов асинхронно.
Обратный вызов после завершения обновления, даже если оно не удастся.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Callback `` | `` FInstanceUpdateDelegate `` | — | — |
| `` bIgnoreCloseDist `` | `` bool `` | — | `` false `` |
| `` bForceHighPriority `` | `` bool `` | — | `` false `` |

`` /Script/CustomizableObject.CustomizableObjectInstance:UpdateSkeletalMeshAsyncResult ``

## `` CustomizableObjectInstanceUsage:AttachTo ``

Прикрепить это использование экземпляра настраиваемого объекта к настраиваемому компоненту скелетной сетки.

Результат — `` void ``.

Категория — CustomizableObjectInstanceUsage.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstanceUsage:AttachTo ``

## `` CustomizableObjectInstanceUsage:GetAttachParent ``

Получить родительский компонент скелетной сетки, к которому прикреплено это использование экземпляра настраиваемого объекта.

Результат — `` USkeletalMeshComponent* ``.

Категория — CustomizableObjectInstanceUsage.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectInstanceUsage:GetAttachParent ``

## `` CustomizableObjectInstanceUsage:GetComponentName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — CustomizableObjectInstanceUsage.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectInstanceUsage:GetComponentName ``

## `` CustomizableObjectInstanceUsage:GetCustomizableObjectInstance ``

В метаданных движка назначение этой функции не описано.

Результат — `` UCustomizableObjectInstance* ``.

Категория — CustomizableObjectInstanceUsage.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectInstanceUsage:GetCustomizableObjectInstance ``

## `` CustomizableObjectInstanceUsage:GetSkipSetReferenceSkeletalMesh ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — CustomizableObjectInstanceUsage.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectInstanceUsage:GetSkipSetReferenceSkeletalMesh ``

## `` CustomizableObjectInstanceUsage:SetComponentName ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — CustomizableObjectInstanceUsage.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObjectInstanceUsage:SetComponentName ``

## `` CustomizableObjectInstanceUsage:SetCustomizableObjectInstance ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — CustomizableObjectInstanceUsage.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CustomizableObjectInstance `` | `` UCustomizableObjectInstance* `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstanceUsage:SetCustomizableObjectInstance ``

## `` CustomizableObjectInstanceUsage:SetSkipSetReferenceSkeletalMesh ``

Задайте true, чтобы избежать автоматической замены скелетной сетки родительского компонента скелетной сетки на эталонную скелетную сетку.
Если для SkipSetSkeletalMeshOnAttach задано значение true, замена выполняться не будет.

Результат — `` void ``.

Категория — CustomizableObjectInstanceUsage.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSkip `` | `` bool `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstanceUsage:SetSkipSetReferenceSkeletalMesh ``

## `` CustomizableObjectInstanceUsage:SetSkipSetSkeletalMeshOnAttach ``

Задайте true, чтобы избежать автоматической замены скелетной сетки родительского компонента скелетной сетки на любую сетку.

Результат — `` void ``.

Категория — CustomizableObjectInstanceUsage.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSkip `` | `` bool `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectInstanceUsage:SetSkipSetSkeletalMeshOnAttach ``

## `` CustomizableObjectInstanceUsage:UpdateSkeletalMeshAsync ``

Обновить скелетную сетку асинхронно.

Результат — `` void ``.

Категория — CustomizableObject.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bNeverSkipUpdate `` | `` bool `` | — | `` false `` |
| `` bIgnoreCloseDist `` | `` bool `` | — | `` false `` |
| `` bForceHighPriority `` | `` bool `` | — | `` false `` |

`` /Script/CustomizableObject.CustomizableObjectInstanceUsage:UpdateSkeletalMeshAsync ``

## `` CustomizableObjectInstanceUsage:UpdateSkeletalMeshAsyncResult ``

Обновить скелетную сетку асинхронно. Обратный вызов после завершения обновления, даже если оно не удастся.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Callback `` | `` FInstanceUpdateDelegate `` | — | — |
| `` bIgnoreCloseDist `` | `` bool `` | — | `` false `` |
| `` bForceHighPriority `` | `` bool `` | — | `` false `` |

`` /Script/CustomizableObject.CustomizableObjectInstanceUsage:UpdateSkeletalMeshAsyncResult ``

## `` CustomizableObjectInstanceUserData:GetAnimationGameplayTags ``

Возвращает список тегов для этого экземпляра.

Результат — `` FGameplayTagContainer ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectInstanceUserData:GetAnimationGameplayTags ``

## `` CustomizableObjectInstanceUserData:SetAnimationGameplayTags ``

Устанавливает список тегов для этого экземпляра.

Результат — `` void ``.

Категория — CustomizableObjectInstance.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InstanceTags `` | `` FGameplayTagContainer `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableObjectInstanceUserData:SetAnimationGameplayTags ``

## `` CustomizableObjectSystem:AddViewCenter ``

Добавить центры просмотра. Используется для генерации экземпляров вокруг при генерации экземпляров в пределах диапазона.

Результат — `` void ``.

Категория — CustomizableObjectSystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCentralActor `` | `` AActor* `` | const | — |

`` /Script/CustomizableObject.CustomizableObjectSystem:AddViewCenter ``

## `` CustomizableObjectSystem:ClearViewCenters ``

Сбросить центры представления. Используется для генерации экземпляров вокруг при генерации экземпляров в пределах диапазона.

Результат — `` void ``.

Категория — CustomizableObjectSystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/CustomizableObject.CustomizableObjectSystem:ClearViewCenters ``

## `` CustomizableObjectSystem:GetAverageBuildTime ``

Возвращает среднее время создания/обновления экземпляра (в мс).

Результат — `` int32 ``.

Категория — Status.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectSystem:GetAverageBuildTime ``

## `` CustomizableObjectSystem:GetInstance ``

Получить одиночный объект. Если он не существует, то он будет создан.

Результат — `` UCustomizableObjectSystem* ``.

Категория — Status.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/CustomizableObject.CustomizableObjectSystem:GetInstance ``

## `` CustomizableObjectSystem:GetInstanceChecked ``

В метаданных движка назначение этой функции не описано.

Результат — `` UCustomizableObjectSystem* ``.

Категория — Status.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/CustomizableObject.CustomizableObjectSystem:GetInstanceChecked ``

## `` CustomizableObjectSystem:GetNumInstances ``

Получить количество построенных и работающих экземпляров.

Результат — `` int32 ``.

Категория — Status.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectSystem:GetNumInstances ``

## `` CustomizableObjectSystem:GetNumPendingInstances ``

Получите количество экземпляров, ожидающих обновления.

Результат — `` int32 ``.

Категория — Status.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectSystem:GetNumPendingInstances ``

## `` CustomizableObjectSystem:GetPluginVersion ``

Узнать версию плагина

Результат — `` FString ``.

Категория — Status.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectSystem:GetPluginVersion ``

## `` CustomizableObjectSystem:GetTextureMemoryUsed ``

Получить объём памяти ГП (в байтах), используемый для текстур, созданных изменяемым объектом.

Результат — `` int64 ``.

Категория — Status.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectSystem:GetTextureMemoryUsed ``

## `` CustomizableObjectSystem:GetTotalInstances ``

Получить общее количество экземпляров, включая собранные и несобранные.

Результат — `` int32 ``.

Категория — Status.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectSystem:GetTotalInstances ``

## `` CustomizableObjectSystem:GetWorkingMemory ``

Получить лимит рабочей памяти Mutable (килобайт). См. SetWorkingMemory(int32).

Результат — `` int32 ``.

Категория — CustomizableObjectSystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableObjectSystem:GetWorkingMemory ``

## `` CustomizableObjectSystem:IsUpdateResultValid ``

Определяет, является ли результат обновления экземпляра действительным.
@return Возвращает значение true, если результат успешен или содержит предупреждения, false — если результат относится к категории ошибок

Результат — `` bool ``.

Категория — Status.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UpdateResult `` | `` EUpdateResult `` | const | — |

`` /Script/CustomizableObject.CustomizableObjectSystem:IsUpdateResultValid ``

## `` CustomizableObjectSystem:IsUpdating ``

Возвращает значение true, если экземпляр был обновлён.

Результат — `` bool ``.

Категория — CustomizableObjectSystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UCustomizableObjectInstance* `` | const | — |

`` /Script/CustomizableObject.CustomizableObjectSystem:IsUpdating ``

## `` CustomizableObjectSystem:RemoveViewCenter ``

Удалить показ центров. Используется для генерации окружающих экземпляров, когда для них учитываются пределы диапазона.

Результат — `` void ``.

Категория — CustomizableObjectSystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCentralActor `` | `` AActor* `` | const | — |

`` /Script/CustomizableObject.CustomizableObjectSystem:RemoveViewCenter ``

## `` CustomizableObjectSystem:SetGenerateInstancesWithinRange ``

Будут созданы экземпляры в диапазоне генерации центров просмотра,
Если экземпляр выходит за пределы диапазона генерации, созданные ресурсы (сетки, текстурированные элементы и т. д.) будут разыменованы, а сетки на компонентах удалены.

Результат — `` void ``.

Категория — CustomizableObjectSystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bActive `` | `` bool `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectSystem:SetGenerateInstancesWithinRange ``

## `` CustomizableObjectSystem:SetInstanceGenerationRange ``

Диапазон генерации экземпляров вокруг центров просмотра, когда mutable.GenerateInstancesWithinRange имеет значение true

Результат — `` void ``.

Категория — CustomizableObjectSystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Distance `` | `` float `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectSystem:SetInstanceGenerationRange ``

## `` CustomizableObjectSystem:SetWorkingMemory ``

Задать лимит рабочей памяти Mutable (килобайт). Mutable будет чистить внутренний кэш, пытаясь сохранить потребление памяти ниже значения WorkingMemory (т. е. это не жесткий лимит).
Лимит рабочей памяти особенно уменьшит объем памяти, необходимой для обновления экземпляров и подгрузки текстур.
Обратите внимание, что Mutable не отслеживает всю свою память (например, память UObjects не отслеживается).
Это значение также можно установить с помощью консольной переменной mutable.WorkingMemory.

Результат — `` void ``.

Категория — CustomizableObjectSystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` KiloBytes `` | `` int32 `` | — | — |

`` /Script/CustomizableObject.CustomizableObjectSystem:SetWorkingMemory ``

## `` CustomizableSkeletalComponent:GetComponentName ``

В метаданных движка назначение этой функции не описано.

Результат — `` FName ``.

Категория — CustomizableSkeletalComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableSkeletalComponent:GetComponentName ``

## `` CustomizableSkeletalComponent:GetCustomizableObjectInstance ``

В метаданных движка назначение этой функции не описано.

Результат — `` UCustomizableObjectInstance* ``.

Категория — CustomizableSkeletalComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/CustomizableObject.CustomizableSkeletalComponent:GetCustomizableObjectInstance ``

## `` CustomizableSkeletalComponent:GetInstanceUsage ``

В метаданных движка назначение этой функции не описано.

Результат — `` UCustomizableObjectInstanceUsage* ``.

Категория — CustomizableSkeletalComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/CustomizableObject.CustomizableSkeletalComponent:GetInstanceUsage ``

## `` CustomizableSkeletalComponent:SetComponentName ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — CustomizableSkeletalComponent.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FName `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableSkeletalComponent:SetComponentName ``

## `` CustomizableSkeletalComponent:SetCustomizableObjectInstance ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — CustomizableSkeletalComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UCustomizableObjectInstance* `` | — | — |

`` /Script/CustomizableObject.CustomizableSkeletalComponent:SetCustomizableObjectInstance ``

## `` CustomizableSkeletalComponent:SetSkipSetReferenceSkeletalMesh ``

Задайте true, чтобы избежать автоматической замены скелетной сетки родительского компонента скелетной сетки на эталонную скелетную сетку.
Если для SkipSetSkeletalMeshOnAttach задано значение true, замена выполняться не будет.

Результат — `` void ``.

Категория — CustomizableSkeletalComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSkip `` | `` bool `` | — | — |

`` /Script/CustomizableObject.CustomizableSkeletalComponent:SetSkipSetReferenceSkeletalMesh ``

## `` CustomizableSkeletalComponent:SetSkipSetSkeletalMeshOnAttach ``

Задайте true, чтобы избежать автоматической замены скелетной сетки родительского компонента скелетной сетки на любую сетку.

Результат — `` void ``.

Категория — CustomizableObjectInstanceUsage.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSkip `` | `` bool `` | — | — |

`` /Script/CustomizableObject.CustomizableSkeletalComponent:SetSkipSetSkeletalMeshOnAttach ``

## `` CustomizableSkeletalComponent:UpdateSkeletalMeshAsync ``

Обновить скелетную сетку асинхронно.

Результат — `` void ``.

Категория — CustomizableSkeletalComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bForceUpdate `` | `` bool `` | — | `` false `` |

`` /Script/CustomizableObject.CustomizableSkeletalComponent:UpdateSkeletalMeshAsync ``

## `` CustomizableSkeletalComponent:UpdateSkeletalMeshAsyncResult ``

Обновить скелетную сетку асинхронно. Обратный вызов после завершения обновления, даже если оно не удастся.

Результат — `` void ``.

Категория — CustomizableSkeletalComponent.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Callback `` | `` FInstanceUpdateDelegate `` | — | — |
| `` bIgnoreCloseDist `` | `` bool `` | — | `` false `` |
| `` bForceHighPriority `` | `` bool `` | — | `` false `` |

`` /Script/CustomizableObject.CustomizableSkeletalComponent:UpdateSkeletalMeshAsyncResult ``

## `` CustomizableSkeletalMeshActor:EnableDebugMaterial ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — CustomizableSkeletalMeshActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bEnableDebugMaterial `` | `` bool `` | — | — |

`` /Script/CustomizableObject.CustomizableSkeletalMeshActor:EnableDebugMaterial ``

## `` CustomizableSkeletalMeshActor:GetCustomizableObjectInstance ``

В метаданных движка назначение этой функции не описано.

Результат — `` UCustomizableObjectInstance* ``.

Категория — CustomizableSkeletalMeshActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/CustomizableObject.CustomizableSkeletalMeshActor:GetCustomizableObjectInstance ``

## `` CustomizableSkeletalMeshActor:GetSkeletalMeshComponent ``

В метаданных движка назначение этой функции не описано.

Результат — `` USkeletalMeshComponent* ``.

Категория — CustomizableSkeletalMeshActor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ComponentName `` | `` FName `` | out, reference, const | — |

`` /Script/CustomizableObject.CustomizableSkeletalMeshActor:GetSkeletalMeshComponent ``

## `` CustomizableSkeletalMeshActor:SetDebugMaterial ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — CustomizableSkeletalMeshActor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDebugMaterial `` | `` UMaterialInterface* `` | — | — |

`` /Script/CustomizableObject.CustomizableSkeletalMeshActor:SetDebugMaterial ``

## `` CustomizableSkeletalMeshActor:SwitchComponentsMaterials ``

НЕ ПОДДЕРЖИВАЕТСЯ

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Private.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UCustomizableObjectInstance* `` | — | — |

`` /Script/CustomizableObject.CustomizableSkeletalMeshActor:SwitchComponentsMaterials ``

## `` DGGUI:GetCustomizableObjectInstanceUsage ``

В метаданных движка назначение этой функции не описано.

Результат — `` UCustomizableObjectInstanceUsage* ``.

Категория — DGGUI.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

`` /Script/CustomizableObject.DGGUI:GetCustomizableObjectInstanceUsage ``

## `` DGGUI:SetCustomizableObjectInstanceUsage ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — DGGUI.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CustomizableObjectInstanceUsage `` | `` UCustomizableObjectInstanceUsage* `` | — | — |

`` /Script/CustomizableObject.DGGUI:SetCustomizableObjectInstanceUsage ``

## `` EachComponentAnimInstanceClassDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SlotIndex `` | `` FName `` | — | — |
| `` AnimInstClass `` | `` TSubclassOf<UAnimInstance> `` | — | — |

`` /Script/CustomizableObject.EachComponentAnimInstanceClassDelegate__DelegateSignature ``

## `` InstanceUpdateDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Result `` | `` FUpdateContext `` | out, reference, const | — |

`` /Script/CustomizableObject.InstanceUpdateDelegate__DelegateSignature ``

## `` ObjectInstanceUpdatedDelegate__DelegateSignature ``

Broadcast when an Instance update has completed.
Notice that Mutable internally can also start an Instance update.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UCustomizableObjectInstance* `` | — | — |

`` /Script/CustomizableObject.ObjectInstanceUpdatedDelegate__DelegateSignature ``

## `` PreSetSkeletalMeshDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Params `` | `` FPreSetSkeletalMeshParams `` | out, reference, const | — |

`` /Script/CustomizableObject.PreSetSkeletalMeshDelegate__DelegateSignature ``

