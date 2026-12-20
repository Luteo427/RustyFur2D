# DynamicMaterial

[Все модули](README.md)

## `` DMMaterialComponent:GetComponentByPath ``

Ищет компонент определённого компонента по пути.

`` /Script/DynamicMaterial.DMMaterialComponent:GetComponentByPath ``

## `` DMMaterialComponent:GetComponentDescription ``

Возвращает описание этого класса или объекта.

`` /Script/DynamicMaterial.DMMaterialComponent:GetComponentDescription ``

## `` DMMaterialComponent:GetComponentPath ``

Возвращает полный путь от модели к этому компоненту.

`` /Script/DynamicMaterial.DMMaterialComponent:GetComponentPath ``

## `` DMMaterialComponent:GetEditableProperties ``

Возвращает список FNames для этого компонента, представляющих редактируемые свойства UPROPERTY.

`` /Script/DynamicMaterial.DMMaterialComponent:GetEditableProperties ``

## `` DMMaterialComponent:GetOuterSafe ``

Выполняет некоторые проверки, чтобы определить возможность безопасного получения внешних элементов, и получает их.

`` /Script/DynamicMaterial.DMMaterialComponent:GetOuterSafe ``

## `` DMMaterialComponent:GetParentComponent ``

Возвращает компонент, которому принадлежит этот компонент в иерархии моделей.

`` /Script/DynamicMaterial.DMMaterialComponent:GetParentComponent ``

## `` DMMaterialComponent:GetTypedParent ``

Возвращает первый компонент заданного типа в иерархии моделей над этим компонентом.

`` /Script/DynamicMaterial.DMMaterialComponent:GetTypedParent ``

## `` DMMaterialComponent:HasComponentBeenAdded ``

Возвращает true, если этот компонент находится в состоянии "Прибавлено" или выше.

`` /Script/DynamicMaterial.DMMaterialComponent:HasComponentBeenAdded ``

## `` DMMaterialComponent:HasComponentBeenCreated ``

Эта проверка фактически бесполезна, потому что компонент создаётся _всегда_. Она приводится здесь для полноты.

`` /Script/DynamicMaterial.DMMaterialComponent:HasComponentBeenCreated ``

## `` DMMaterialComponent:HasComponentBeenRemoved ``

Возвращает true, если этот компонент находится в состоянии "Удалено" или выше.

`` /Script/DynamicMaterial.DMMaterialComponent:HasComponentBeenRemoved ``

## `` DMMaterialComponent:IsComponentAdded ``

Возвращает true, если этот компонент находится в состоянии "Прибавлено".

`` /Script/DynamicMaterial.DMMaterialComponent:IsComponentAdded ``

## `` DMMaterialComponent:IsComponentCreated ``

 Возвращает true, если этот компонент находится в первоначальном состоянии "Создано" и не перемещён в состояние "Добавлено" или "Удалено".

`` /Script/DynamicMaterial.DMMaterialComponent:IsComponentCreated ``

## `` DMMaterialComponent:IsComponentRemoved ``

Возвращает true, если этот компонент находится в состоянии "Удалено".

`` /Script/DynamicMaterial.DMMaterialComponent:IsComponentRemoved ``

## `` DMMaterialComponent:IsComponentValid ``

Проверяет флаги объекта и IsValid()

`` /Script/DynamicMaterial.DMMaterialComponent:IsComponentValid ``

## `` DMMaterialComponent:IsPropertyVisible ``

Возвращает true, если заданное имя UPROPERTY можно редактировать.

`` /Script/DynamicMaterial.DMMaterialComponent:IsPropertyVisible ``

## `` DMMaterialComponent:SetComponentState ``

Изменяет состояние компонента на новое. Не должен использоваться для указания состояния "Создан".

`` /Script/DynamicMaterial.DMMaterialComponent:SetComponentState ``

## `` DMMaterialComponent:Update ``

Событие, которое запускается при изменении этого компонента или подкомпонента, чтобы вызвать другие обновления в модели.

`` /Script/DynamicMaterial.DMMaterialComponent:Update ``

## `` DMMaterialComponentDynamic:GeResolvedParentComponent ``

Вычисляет и возвращает компонент, на котором основана эта динамика.

`` /Script/DynamicMaterial.DMMaterialComponentDynamic:GeResolvedParentComponent ``

## `` DMMaterialLinkedComponent:SetParentComponent ``

Задаёт компонент связанного родительского элемента.

`` /Script/DynamicMaterial.DMMaterialLinkedComponent:SetParentComponent ``

## `` DMMaterialParameter:RenameParameter ``

Изменяет название параметра, зарегистрированное в модели.

`` /Script/DynamicMaterial.DMMaterialParameter:RenameParameter ``

## `` DMMaterialValue:ApplyDefaultValue ``

Подклассы должны реализовывать SetDefaultValue.

`` /Script/DynamicMaterial.DMMaterialValue:ApplyDefaultValue ``

## `` DMMaterialValue:CreateMaterialValue ``

Создаёт новое значение материала и инициализирует его с заданной моделью материала.

`` /Script/DynamicMaterial.DMMaterialValue:CreateMaterialValue ``

## `` DMMaterialValue:GetDescription ``

Комбинация названия параметра и названия типа. Это может быть автоматически сгенерированное название параметра.

`` /Script/DynamicMaterial.DMMaterialValue:GetDescription ``

## `` DMMaterialValue:GetMaterialModel ``

Возвращает владеющую модель материала (владельца этого объекта).

`` /Script/DynamicMaterial.DMMaterialValue:GetMaterialModel ``

## `` DMMaterialValue:GetMaterialParameterName ``

Возвращает явно заданное или автоматически сгенерированное название параметра.

`` /Script/DynamicMaterial.DMMaterialValue:GetMaterialParameterName ``

## `` DMMaterialValue:GetParameter ``

Возвращает компонент параметра, которым управляет это значение. Существует, только если задано имя параметра.

`` /Script/DynamicMaterial.DMMaterialValue:GetParameter ``

## `` DMMaterialValue:GetType ``

Возвращает тип значения, представленный перечислениями возможных базовых типов.

`` /Script/DynamicMaterial.DMMaterialValue:GetType ``

## `` DMMaterialValue:GetTypeName ``

Использует библиотеку определения значений, чтобы получить название базового типа перечисления.

`` /Script/DynamicMaterial.DMMaterialValue:GetTypeName ``

## `` DMMaterialValue:IsLocal ``

Возвращает true, если это значение принадлежит конкретному компоненту, а не является глобальным значением, принадлежащим модели напрямую.

`` /Script/DynamicMaterial.DMMaterialValue:IsLocal ``

## `` DMMaterialValue:ResetDefaultValue ``

Сбрасывает до значения по умолчанию. 0, nullptr и т. д.

`` /Script/DynamicMaterial.DMMaterialValue:ResetDefaultValue ``

## `` DMMaterialValue:SetParameterName ``

Задаёт определённое название параметра, переопределяя назначаемое автоматически, если предусмотрена база названий, либо возвращая исходное,
если нет базы названий (NAME_None). Когда задаётся определённое название, в модели создаётся и регистрируется
компонент параметра.

`` /Script/DynamicMaterial.DMMaterialValue:SetParameterName ``

## `` DMMaterialValueDynamic:GetParentValue ``

Перерассчитывает (при необходимости) и возвращает значение, на котором основано это динамическое значение.

`` /Script/DynamicMaterial.DMMaterialValueDynamic:GetParentValue ``

## `` DMMaterialValueDynamic:IsDefaultValue ``

Возвращает true, если значение динамики этого значения совпадает с родительским.

`` /Script/DynamicMaterial.DMMaterialValueDynamic:IsDefaultValue ``

## `` DMMaterialValueFloat:GetValueRange ``

Диапазон значений любого компонента с плавающей запятой. Если оба значения совпадают, не задаётся.

`` /Script/DynamicMaterial.DMMaterialValueFloat:GetValueRange ``

## `` DMMaterialValueFloat:HasValueRange ``

Возвращает true, если задан диапазон значений. Имеет значение true, если минимум и максимум не совпадают.

`` /Script/DynamicMaterial.DMMaterialValueFloat:HasValueRange ``

## `` DMMaterialValueFloat:SetValueRange ``

Задаёт диапазон возможных значений. Чтобы отключить, установите одинаковые значения min и max.

`` /Script/DynamicMaterial.DMMaterialValueFloat:SetValueRange ``

## `` DMMaterialValueTexture:HasAlpha ``

Возвращает true, если значение текстуры имеет альфа-канал

`` /Script/DynamicMaterial.DMMaterialValueTexture:HasAlpha ``

## `` DMParameterContainer:CopyParametersFrom ``

Копирует параметрическое значение указанного значения в это значение, если возможно.

`` /Script/DynamicMaterial.DMParameterContainer:CopyParametersFrom ``

## `` DMRenderTargetRenderer:AsyncUpdateRenderTarget ``

Обновляет содержимое динамической текстуры, повторно отрисовывая и по возможности изменяя её размер, в конце кадра.

`` /Script/DynamicMaterial.DMRenderTargetRenderer:AsyncUpdateRenderTarget ``

## `` DMRenderTargetRenderer:CreateRenderTargetRenderer ``

Создаёт отрисовку заданного класса и инициализирует её.

`` /Script/DynamicMaterial.DMRenderTargetRenderer:CreateRenderTargetRenderer ``

## `` DMRenderTargetRenderer:GetRenderTargetValue ``

Возвращает целевое значение отрисовки (внешние границы объекта).

`` /Script/DynamicMaterial.DMRenderTargetRenderer:GetRenderTargetValue ``

## `` DMRenderTargetRenderer:IsUpdating ``

Возвращает true, если выполняется повторная отрисовка этой цели.

`` /Script/DynamicMaterial.DMRenderTargetRenderer:IsUpdating ``

## `` DMRenderTargetRenderer:UpdateRenderTarget ``

Обновляет содержимое динамической текстуры, повторно отрисовывая и по возможности изменяя её размер.

`` /Script/DynamicMaterial.DMRenderTargetRenderer:UpdateRenderTarget ``

## `` DMTextureUVDynamic:GetOffset ``

Возвращает динамическое значение этого свойства.

`` /Script/DynamicMaterial.DMTextureUVDynamic:GetOffset ``

## `` DMTextureUVDynamic:GetParentTextureUV ``

Перерассчитывает и возвращает родительскую UV-развёртку текстуры на основе родительской модели.

`` /Script/DynamicMaterial.DMTextureUVDynamic:GetParentTextureUV ``

## `` DMTextureUVDynamic:GetPivot ``

Возвращает динамическое значение этого свойства.

`` /Script/DynamicMaterial.DMTextureUVDynamic:GetPivot ``

## `` DMTextureUVDynamic:GetRotation ``

Возвращает динамическое значение этого свойства.

`` /Script/DynamicMaterial.DMTextureUVDynamic:GetRotation ``

## `` DMTextureUVDynamic:GetTiling ``

Возвращает динамическое значение этого свойства.

`` /Script/DynamicMaterial.DMTextureUVDynamic:GetTiling ``

## `` DMTextureUVDynamic:SetOffset ``

Задаёт динамическое значение этого свойства.

`` /Script/DynamicMaterial.DMTextureUVDynamic:SetOffset ``

## `` DMTextureUVDynamic:SetPivot ``

Задаёт динамическое значение этого свойства.

`` /Script/DynamicMaterial.DMTextureUVDynamic:SetPivot ``

## `` DMTextureUVDynamic:SetRotation ``

Задаёт динамическое значение этого свойства.

`` /Script/DynamicMaterial.DMTextureUVDynamic:SetRotation ``

## `` DMTextureUVDynamic:SetTiling ``

Задаёт динамическое значение этого свойства.

`` /Script/DynamicMaterial.DMTextureUVDynamic:SetTiling ``

## `` DMValueDefinitionLibrary:BP_AreTypesCompatible ``

Возвращает информацию о возможности или невозможности соединения между собой заданных типов как входных или выходных.

`` /Script/DynamicMaterial.DMValueDefinitionLibrary:BP_AreTypesCompatible ``

## `` DMValueDefinitionLibrary:GetTypeForFloatCount ``

Преобразует количество чисел с плавающей запятой в тип значения

`` /Script/DynamicMaterial.DMValueDefinitionLibrary:GetTypeForFloatCount ``

## `` DMValueDefinitionLibrary:GetValueDefinition ``

Возвращает определение значения заданного типа.

`` /Script/DynamicMaterial.DMValueDefinitionLibrary:GetValueDefinition ``

## `` DMValueDefinitionLibrary:GetValueTypes ``

Возвращает массив доступных типов значений, за исключением общих типов (таких как None или Max).

`` /Script/DynamicMaterial.DMValueDefinitionLibrary:GetValueTypes ``

## `` DynamicMaterialInstance:GetMaterialModel ``

Перерассчитывает базовую модель материала, используемую с этим экземпляром, и возвращает её.

`` /Script/DynamicMaterial.DynamicMaterialInstance:GetMaterialModel ``

## `` DynamicMaterialInstance:GetMaterialModelBase ``

Возвращает модель материала, связанную с этим материалом конструктора материалов.

`` /Script/DynamicMaterial.DynamicMaterialInstance:GetMaterialModelBase ``

## `` DynamicMaterialModel:AddValue ``

Создаёт новое значение заданного класса и возвращает его.

`` /Script/DynamicMaterial.DynamicMaterialModel:AddValue ``

## `` DynamicMaterialModel:BP_GetEditorOnlyData ``

Возвращает для этой модели данные только для редактора.

`` /Script/DynamicMaterial.DynamicMaterialModel:BP_GetEditorOnlyData ``

## `` DynamicMaterialModel:GetComponentByPath ``

Ищет модель определённого компонента по пути.

`` /Script/DynamicMaterial.DynamicMaterialModel:GetComponentByPath ``

## `` DynamicMaterialModel:GetGlobalParameterValue ``

Возвращает определённое значение глобального параметра (например, глобальную непрозрачность) для указанного имени объекта (см. имена FName глобальных параметров) или nullptr.

`` /Script/DynamicMaterial.DynamicMaterialModel:GetGlobalParameterValue ``

## `` DynamicMaterialModel:GetGlobalParameterValueForMaterialProperty ``

Возвращает определённое значение глобального параметра (например, глобальную непрозрачность) для указанного названия материала или nullptr.

`` /Script/DynamicMaterial.DynamicMaterialModel:GetGlobalParameterValueForMaterialProperty ``

## `` DynamicMaterialModel:GetValueByName ``

Возвращает определённое значение (не глобального параметра) для указанного имени объекта.

`` /Script/DynamicMaterial.DynamicMaterialModel:GetValueByName ``

## `` DynamicMaterialModel:GetValues ``

Возвращает массив значений (не глобального параметра), используемых в этой модели.

`` /Script/DynamicMaterial.DynamicMaterialModel:GetValues ``

## `` DynamicMaterialModel:HasParameterName ``

Возвращает true, если в этой модели существует параметр с указанным именем.
Не будет включать автоматически сгенерированные имена параметров компонента.

`` /Script/DynamicMaterial.DynamicMaterialModel:HasParameterName ``

## `` DynamicMaterialModel:IsModelValid ``

Возвращает это, если IsValid() и не уничтожается.

`` /Script/DynamicMaterial.DynamicMaterialModel:IsModelValid ``

## `` DynamicMaterialModelBase:GetDynamicMaterialInstance ``

Возвращает материал конструктора материалов, содержащий эту модель, если она существует.

`` /Script/DynamicMaterial.DynamicMaterialModelBase:GetDynamicMaterialInstance ``

## `` DynamicMaterialModelBase:GetGeneratedMaterial ``

Возвращает UMaterial из рассчитанной модели материалов.

`` /Script/DynamicMaterial.DynamicMaterialModelBase:GetGeneratedMaterial ``

## `` DynamicMaterialModelBase:ResolveMaterialModel ``

Возвращает модель конструктора материалов, которая является основой для этой модели.
Будет этим объектом для модели.
Это будет родительская модель для экземпляра модели.

`` /Script/DynamicMaterial.DynamicMaterialModelBase:ResolveMaterialModel ``

## `` DynamicMaterialModelDynamic:Create ``

Создать новый экземпляр модели конструктора материалов на основе родительской модели.
@param InOuter Может быть переходным пакетом, пакетом ресурса или материалом конструктора материалов.
@return Новый экземпляр модели конструктора материалов, компоненты которого уже инициализированы.

`` /Script/DynamicMaterial.DynamicMaterialModelDynamic:Create ``

## `` DynamicMaterialModelDynamic:GetComponentByPath ``

Ищет компонент по заданному пути.

`` /Script/DynamicMaterial.DynamicMaterialModelDynamic:GetComponentByPath ``

## `` DynamicMaterialModelDynamic:GetComponentDynamic ``

Возвращает компонент с заданным именем или nullptr.

`` /Script/DynamicMaterial.DynamicMaterialModelDynamic:GetComponentDynamic ``

## `` DynamicMaterialModelDynamic:GetParentModel ``

Перерассчитывает и возвращает родительскую модель на основе ParentModelSoft, сохраняя её в переходной модели ParentModel.

`` /Script/DynamicMaterial.DynamicMaterialModelDynamic:GetParentModel ``

## `` DynamicMaterialModelEditorOnlyDataInterface:RequestMaterialBuild ``

Вызывается, когда для модели требуется перестройка материала.

`` /Script/DynamicMaterial.DynamicMaterialModelEditorOnlyDataInterface:RequestMaterialBuild ``

