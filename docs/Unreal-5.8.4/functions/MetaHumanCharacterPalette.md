# MetaHumanCharacterPalette

[Все модули](README.md)

## `` MetaHumanCharacterActorInterface:GetMetaHumanInstance ``

Возвращает экземпляр MetaHuman, который в настоящее время использует этот актор, даже если он не был задан через SetMetaHumanInstance.

`` /Script/MetaHumanCharacterPalette.MetaHumanCharacterActorInterface:GetMetaHumanInstance ``

## `` MetaHumanCharacterActorInterface:SetMetaHumanInstance ``

Инициализирует актор из указанного экземпляра MetaHuman.

Эта функция вызывается при изменении экземпляра, поэтому разработчики *должны* при её вызове выполнять повторную сборку на основе переданного экземпляра, даже если этот экземпляр уже был установлен для данного актора.



Самый простой способ сделать это — вызвать функцию GetAssemblyOutput, которая запускает повторную сборку только
при необходимости.

`` /Script/MetaHumanCharacterPalette.MetaHumanCharacterActorInterface:SetMetaHumanInstance ``

## `` MetaHumanCharacterInstanceBlueprintLibrary:DuplicateMetaHumanInstance ``

Создаёт новый временный UMetaHumanInstance, который является несобранным дубликатом исходного.

@param Source Экземпляр для дублирования. Если параметр равен null, возвращает null.
@param Outer Необязательный внешний объект для нового экземпляра. Если null, используется временный пакет.
@return Новый экземпляр или null, если параметр Source имел значение null.

`` /Script/MetaHumanCharacterPalette.MetaHumanCharacterInstanceBlueprintLibrary:DuplicateMetaHumanInstance ``

## `` MetaHumanCharacterInstanceBlueprintLibrary:GetAllowedItemKeysForSlot ``

Возвращает ключи элементов для указанной ячейки, которые разрешены конвейером Collection
Pipeline экземпляра с учётом текущего выбора ячеек в этом экземпляре.

Используйте это, чтобы узнать: «с учётом уже выбранного, какие элементы теперь можно выбрать для SlotName?»
Например, после выбора тела функция может вернуть головы, совместимые с этим телом.

`` /Script/MetaHumanCharacterPalette.MetaHumanCharacterInstanceBlueprintLibrary:GetAllowedItemKeysForSlot ``

## `` MetaHumanCharacterInstanceBlueprintLibrary:GetInstanceParameterItemPaths ``

Возвращает все пути элементов в этом экземпляре, для которых определены какие-либо параметры экземпляра.

Пустой путь представляет саму Collection.

`` /Script/MetaHumanCharacterPalette.MetaHumanCharacterInstanceBlueprintLibrary:GetInstanceParameterItemPaths ``

## `` MetaHumanCharacterInstanceBlueprintLibrary:GetInstanceParametersForItem ``

@brief Получает список всех параметров экземпляра для указанного элемента.

`` /Script/MetaHumanCharacterPalette.MetaHumanCharacterInstanceBlueprintLibrary:GetInstanceParametersForItem ``

## `` MetaHumanCharacterInstanceBlueprintLibrary:TryGetInstanceParameter ``

Найти один параметр в экземпляре по пути элемента и имени.

@return true, если найден.

`` /Script/MetaHumanCharacterPalette.MetaHumanCharacterInstanceBlueprintLibrary:TryGetInstanceParameter ``

## `` MetaHumanCharacterInstanceParameterBlueprintLibrary:GetObjectInstanceParameter ``

Получить значение объекта для параметра типа Object.

@param OutValue Получает текущее значение; возможно nullptr, если параметр не задан.
@return true, если чтение выполнено успешно; false при несоответствии типов или если параметр не удалось
 найти в экземпляре.

`` /Script/MetaHumanCharacterPalette.MetaHumanCharacterInstanceParameterBlueprintLibrary:GetObjectInstanceParameter ``

## `` MetaHumanCharacterInstanceParameterBlueprintLibrary:GetSoftObjectInstanceParameter ``

Получить путь к мягкому объекту для параметра типа SoftObject.

@param OutValue Получает текущий путь, который может быть пустым, если параметр не задан.
@return true, если чтение выполнено успешно.

`` /Script/MetaHumanCharacterPalette.MetaHumanCharacterInstanceParameterBlueprintLibrary:GetSoftObjectInstanceParameter ``

## `` MetaHumanCharacterInstanceParameterBlueprintLibrary:SetObjectInstanceParameter ``

Задать значение объекта для параметра типа Object.

Класс предоставленного объекта должен быть производным от FMetaHumanCharacterInstanceParameter::ObjectClass.
Передайте nullptr, чтобы очистить параметр.

@return true, если запись выполнена успешно.

`` /Script/MetaHumanCharacterPalette.MetaHumanCharacterInstanceParameterBlueprintLibrary:SetObjectInstanceParameter ``

## `` MetaHumanCharacterInstanceParameterBlueprintLibrary:SetSoftObjectInstanceParameter ``

Задать значение мягкого объекта для параметра типа SoftObject.

Класс ресурса по ссылке (при загрузке) должен быть производным от
FMetaHumanCharacterInstanceParameter::ObjectClass. Передайте пустой мягкий указатель, чтобы очистить.

@return true, если запись выполнена успешно.

`` /Script/MetaHumanCharacterPalette.MetaHumanCharacterInstanceParameterBlueprintLibrary:SetSoftObjectInstanceParameter ``

## `` MetaHumanCharacterPalette:TryAddItemFromWardrobeItem ``

Добавляет в палитру предмет гардероба.

Предмет гардероба должен быть автономным ресурсом, а не внутренним предметом гардероба из
другой палитры.

`` /Script/MetaHumanCharacterPalette.MetaHumanCharacterPalette:TryAddItemFromWardrobeItem ``

## `` MetaHumanCollection:GetDisallowedPipelineClasses ``

Возвращает список классов конвейера коллекций, которые *не должны* быть доступны для выбора в редакторе коллекций.

Используется для исключения конвейеров, предназначенных только для MetaHuman Creator.

`` /Script/MetaHumanCharacterPalette.MetaHumanCollection:GetDisallowedPipelineClasses ``

## `` MetaHumanCollectionBlueprintLibrary:GetAllItemKeys ``

Возвращает ключи всех элементов в палитре.

`` /Script/MetaHumanCharacterPalette.MetaHumanCollectionBlueprintLibrary:GetAllItemKeys ``

## `` MetaHumanCollectionBlueprintLibrary:GetItemDisplayName ``

Возвращает отображаемое имя элемента или пустой текст, если ключ не найден.

`` /Script/MetaHumanCharacterPalette.MetaHumanCollectionBlueprintLibrary:GetItemDisplayName ``

## `` MetaHumanCollectionBlueprintLibrary:GetItemKeysForPrincipalAsset ``

Возвращает ключи элементов в палитре, основным ресурсом которых является указанный ресурс.

Возможно несколько результатов, если палитра содержит несколько вариаций одного и того же
ресурса.

`` /Script/MetaHumanCharacterPalette.MetaHumanCollectionBlueprintLibrary:GetItemKeysForPrincipalAsset ``

## `` MetaHumanCollectionBlueprintLibrary:GetItemKeysForSlot ``

Возвращает ключи элементов, предназначенных для указанной виртуальной ячейки.

Имя ячейки разрешается через конвейер, поэтому вызывающий код может безопасно передавать имена виртуальных ячеек
(те же имена, которые возвращает GetSlotNames).

`` /Script/MetaHumanCharacterPalette.MetaHumanCollectionBlueprintLibrary:GetItemKeysForSlot ``

## `` MetaHumanCollectionBlueprintLibrary:GetItemKeysForWardrobeItem ``

Возвращает ключи элементов в палитре, которые ссылаются на указанный внешний предмет гардероба.

`` /Script/MetaHumanCharacterPalette.MetaHumanCollectionBlueprintLibrary:GetItemKeysForWardrobeItem ``

## `` MetaHumanCollectionBlueprintLibrary:GetItemSlotName ``

Возвращает имя ячейки, для которой создан элемент, или NAME_None, если ключ не найден.

`` /Script/MetaHumanCharacterPalette.MetaHumanCollectionBlueprintLibrary:GetItemSlotName ``

## `` MetaHumanCollectionBlueprintLibrary:GetPipelineSpecification ``

Возвращает спецификацию конвейера для конвейера палитры. Может быть null, если конвейер не задан
или если конвейер не предоставляет спецификацию.

`` /Script/MetaHumanCharacterPalette.MetaHumanCollectionBlueprintLibrary:GetPipelineSpecification ``

## `` MetaHumanCollectionBlueprintLibrary:GetSlotNames ``

Возвращает имена виртуальных ячеек, определённые конвейером палитры.

Выбор ячеек в экземпляре MetaHuman должен быть нацелен на виртуальные ячейки; реальные (базовые) ячейки
являются деталью реализации конвейера.

`` /Script/MetaHumanCharacterPalette.MetaHumanCollectionBlueprintLibrary:GetSlotNames ``

## `` MetaHumanInstance:Assemble ``

Выполняет функцию компоновки в конвейере соответствующего персонажа для заполнения AssemblyOutput.

Корректно завершается сбоем, если коллекция MetaHuman не задана.

`` /Script/MetaHumanCharacterPalette.MetaHumanInstance:Assemble ``

## `` MetaHumanInstance:ClearAssemblyOutput ``

Очищает результат последней компоновки.

После вызова этой функции GetAssemblyOutput вернёт пустую структуру.

`` /Script/MetaHumanCharacterPalette.MetaHumanInstance:ClearAssemblyOutput ``

## `` MetaHumanInstance:GetAssemblyOutput ``

Выполняет сборку при необходимости и возвращает результат сборки.

`` /Script/MetaHumanCharacterPalette.MetaHumanInstance:GetAssemblyOutput ``

## `` MetaHumanInstance:GetExistingAssemblyOutput ``

В большинстве случаев вместо этой функции следует использовать GetAssemblyOutput.

Возвращает существующий результат сборки, если он есть.

Это полезно в контексте, допускающем только константные вызовы, когда сборка запускается по другому
пути или когда требуется намеренно избежать запуска сборки, если она ещё не была выполнена.

`` /Script/MetaHumanCharacterPalette.MetaHumanInstance:GetExistingAssemblyOutput ``

## `` MetaHumanInstance:GetMetaHumanCollection ``

Возвращает коллекцию MetaHuman, на основе которой будет собран этот экземпляр.

Возвращает nullptr, если коллекция не задана.

`` /Script/MetaHumanCharacterPalette.MetaHumanInstance:GetMetaHumanCollection ``

## `` MetaHumanInstance:IsAssembled ``

Возвращает true, если экземпляр собран и актуален.

`` /Script/MetaHumanCharacterPalette.MetaHumanInstance:IsAssembled ``

## `` MetaHumanInstance:SetMetaHumanCollection ``

Задать коллекцию MetaHuman, на основе которой будет собран этот экземпляр.

Для очистки существующей коллекции вызовите с nullptr.

`` /Script/MetaHumanCharacterPalette.MetaHumanInstance:SetMetaHumanCollection ``

## `` MetaHumanInstance:SetSingleSlotSelection ``

Удалить любые существующие области выделения для этой ячейки и выбрать только заданный предмет.

Для ItemKey со значением NAME_None в этой ячейке не будет выбираться никакой предмет.

`` /Script/MetaHumanCharacterPalette.MetaHumanInstance:SetSingleSlotSelection ``

## `` MetaHumanInstance:TryAddSlotSelection ``

Добавляет выделение указанной ячейки, если это допустимо, т. е. не разрешается дублировать выделение или выделять несколько элементов для ячеек, которые этого не разрешают

`` /Script/MetaHumanCharacterPalette.MetaHumanInstance:TryAddSlotSelection ``

## `` MetaHumanPaletteItemPathBlueprintLibrary:MakeItemPath ``

@brief Строит FMetaHumanPaletteItemPath из FMetaHumanPaletteItemKey.

Предоставляется как функция Make для FMetaHumanPaletteItemPath.

`` /Script/MetaHumanCharacterPalette.MetaHumanPaletteItemPathBlueprintLibrary:MakeItemPath ``

## `` MetaHumanPaletteKeyBlueprintLibrary:IsNull ``

@brief Возвращает true, если ключ является нулевым ключом элемента (не ссылается ни на какой ресурс).

`` /Script/MetaHumanCharacterPalette.MetaHumanPaletteKeyBlueprintLibrary:IsNull ``

## `` MetaHumanPaletteKeyBlueprintLibrary:ReferencesSameAsset ``

@brief Возвращает значение true, если другой ключ идентичен этому, за исключением вариации

`` /Script/MetaHumanCharacterPalette.MetaHumanPaletteKeyBlueprintLibrary:ReferencesSameAsset ``

## `` MetaHumanPaletteKeyBlueprintLibrary:ToAssetNameString ``

@brief Создаёт строку, подходящую для использования в качестве части названия ресурса

`` /Script/MetaHumanCharacterPalette.MetaHumanPaletteKeyBlueprintLibrary:ToAssetNameString ``

## `` MetaHumanPipelineSlotSelectionBlueprintLibrary:MakeSlotSelection ``

Создать выбор ячейки для виртуальной ячейки в самой Collection.

`` /Script/MetaHumanCharacterPalette.MetaHumanPipelineSlotSelectionBlueprintLibrary:MakeSlotSelection ``

