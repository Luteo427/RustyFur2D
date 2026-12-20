# SmartObjectsModule

[Все модули](README.md)

## `` SmartObjectBlueprintFunctionLibrary:AddMultipleSmartObjects ``

Добавляет в симуляцию все смарт-объекты для нескольких акторов.
@param SmartObjectActors Акторы, содержащие смарт-объекты, которые добавляются в симуляцию
@return True, если запрошенная операция выполнена успешно., в противном случае — false

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:AddMultipleSmartObjects ``

## `` SmartObjectBlueprintFunctionLibrary:AddOrRemoveMultipleSmartObjects ``

Добавляет в симуляцию все смарт-объекты для нескольких акторов или удаляет их согласно \'bAdd\'.
@param SmartObjectActors Акторы, содержащие добавляемые в симуляцию или удаляемые из неё смарт-объекты
@param bAdd Указывает, что нужно сделать со смарт-объектами в симуляции — добавить или удалить
@return Возвращает true, если все акторы были допустимы и запрошенная операция выполнена успешно, в противном случае возвращает false
@note Удаление смарт-объекта из симуляции прерывает активные взаимодействия. Если нужно просто
сделать объект недоступным для запросов, попробуйте использовать одну из функций SetSmartObjectEnabled для нормального
завершения активных взаимодействий.
@see См. SetSmartObjectEnabled, SetMultipleSmartObjectsEnabled

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:AddOrRemoveMultipleSmartObjects ``

## `` SmartObjectBlueprintFunctionLibrary:AddOrRemoveSmartObject ``

Добавляет в симуляцию все смарт-объекты для актора или удаляет их согласно \'bAdd\'.
@param SmartObjectActor Актор, содержащий добавляемые в симуляцию или удаляемые из неё смарт-объекты
@param bAdd Указывает, что нужно сделать со смарт-объектами в симуляции — добавить или удалить
@return Возвращает true, если запрошенная операция выполнена успешно, в противном случае возвращает false
@note Удаление смарт-объекта из симуляции прерывает активные взаимодействия. Если нужно просто
сделать объект недоступным для запросов, попробуйте использовать одну из функций SetSmartObjectEnabled для нормального
завершения активных взаимодействий.
@see См. SetSmartObjectEnabled, SetMultipleSmartObjectsEnabled

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:AddOrRemoveSmartObject ``

## `` SmartObjectBlueprintFunctionLibrary:AddSmartObject ``

Добавляет в симуляцию все смарт-объекты для актора.
@param SmartObjectActor Актор, содержащий смарт-объекты для добавления в симуляцию
@return True, если запрошенная операция выполнена успешно; в противном случае — false

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:AddSmartObject ``

## `` SmartObjectBlueprintFunctionLibrary:Conv_SmartObjectClaimHandleToString ``

Конвертирует значение SmartObjectClaimHandle в строку

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:Conv_SmartObjectClaimHandleToString ``

## `` SmartObjectBlueprintFunctionLibrary:Conv_SmartObjectDefinitionToString ``

Конвертирует значение SmartObjectDefinition в строку

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:Conv_SmartObjectDefinitionToString ``

## `` SmartObjectBlueprintFunctionLibrary:Conv_SmartObjectHandleToString ``

Конвертирует значение SmartObjectHandle в строку

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:Conv_SmartObjectHandleToString ``

## `` SmartObjectBlueprintFunctionLibrary:Conv_SmartObjectRequestResultToString ``

Конвертирует значение SmartObjectRequestResult в строку

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:Conv_SmartObjectRequestResultToString ``

## `` SmartObjectBlueprintFunctionLibrary:Conv_SmartObjectSlotHandleToString ``

Конвертирует значение SmartObjectSlotHandle в строку

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:Conv_SmartObjectSlotHandleToString ``

## `` SmartObjectBlueprintFunctionLibrary:Equal_SmartObjectHandleSmartObjectHandle ``

Возвращает true, если SmartObjectHandle A равно SmartObjectHandle B (A == B)

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:Equal_SmartObjectHandleSmartObjectHandle ``

## `` SmartObjectBlueprintFunctionLibrary:Equal_SmartObjectSlotHandleSmartObjectSlotHandle ``

Возвращает true, если SmartObjectSlotHandle A равно SmartObjectSlotHandle B (A == B)

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:Equal_SmartObjectSlotHandleSmartObjectSlotHandle ``

## `` SmartObjectBlueprintFunctionLibrary:FindSmartObjectsInActor ``

Найти заданный актор для кандидатов ячеек с учётом критериев запроса и условий выбора.

@param Filter Параметры, определяющие область и критерии поиска
@param SearchActor Актор для поиска
@param OutResults Список кандидатов ячеек для смарт-объектов, найденных в диапазоне
@param UserActor Используется для создания дополнительных данных, которые могут быть предоставлены для привязки значений в контексте оценки условий

@return True, если был найден хотя бы один кандидат.

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:FindSmartObjectsInActor ``

## `` SmartObjectBlueprintFunctionLibrary:FindSmartObjectsInComponent ``

Найти заданный компонент смарт-объекта для кандидатов ячеек с учётом критериев запроса и условий выбора.

@param Filter Параметры, определяющие критерии и область поиска
@param SmartObjectComponent Компонент для поиска
@param OutResults Список кандидатов ячеек для смарт-объектов, найденных в диапазоне
@param UserActor  Используется для создания дополнительных данных, которые могут быть предоставлены для привязки значений в контексте оценки условий

@return True, если был найден хотя бы один кандидат.

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:FindSmartObjectsInComponent ``

## `` SmartObjectBlueprintFunctionLibrary:FindSmartObjectsInList ``

Выполнить поиск в списке определённых акторов (часто из запроса физики) кандидатов ячеек с учётом критериев запроса и условий выбора.

@param WorldContextObject Объект, используемый для получения SmartObjectSubsystem из связанного мира.
@param Filter Параметры, определяющие область и критерии поиска
@param ActorList Упорядоченный список акторов для поиска
@param OutResults Список кандидатов ячеек для смарт-объектов, найденных в диапазоне
@param UserData Дополнительные данные, которые могут быть предоставлены для привязки значений в контексте оценки условий

@return True, если был найден хотя бы один кандидат.

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:FindSmartObjectsInList ``

## `` SmartObjectBlueprintFunctionLibrary:FindSmartObjectsInTargetingRequest ``

Выполнить поиск смарт-объектов, соответствующих критериям запроса, в результатах заданного запроса дескриптора прицеливания

@param WorldContextObject Объект, используемый для получения элемента SmartObjectSubsystem из связанного мира.
@param Filter Параметры, определяющие критерии и область поиска
@param TargetingHandle Дескриптор прицеливания для запроса, в результатах которого выполняется поиск смарт-объектов
@param OutResults Список кандидатов ячеек для смарт-объектов, найденных в диапазоне
@param UserActor Используется для создания дополнительных данных, которые могут быть предоставлены для привязки значений в контексте оценки условий

@return True, если был найден хотя бы один кандидат.

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:FindSmartObjectsInTargetingRequest ``

## `` SmartObjectBlueprintFunctionLibrary:GetNumSlotEntrances ``

Возвращает количество аннотаций входа в ячейке.
Используйте это для итерации входов с помощью GetSlotEntranceOffsetAndRotation.
@param Определение смарт-объекта для запроса
@param SlotIndex Индекс ячейки для запроса
@return Количество аннотаций входа в ячейке или 0, если определение или ячейка недопустимы

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:GetNumSlotEntrances ``

## `` SmartObjectBlueprintFunctionLibrary:GetSlotDefinitionDataByType ``

Возвращает все записи данных определения определённого типа структуры из DefinitionData ячейки.
Задать выходной контакт для желаемого типа структуры (должен наследоваться от FSmartObjectDefinitionData) для фильтрации результатов.
Возвращаемый массив содержит копии всех совпадающих записей, безопасные для доступа к чтению Blueprint.
@note Если тип вывода является базовым классом, а фактические данные — производным типом, будут скопированы только поля базового класса
 (усечение структуры). Использовать наиболее конкретный тип, необходимый для получения полных данных.
@param Definition Определение смарт-объекта для запроса
@param SlotIndex Индекс ячейки для запроса
@param OutDefinitionData Выходной массив соответствующих структур данных определения (тип определяется подключением контакта)
@return True, если найдена хотя бы одна соответствующая запись

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:GetSlotDefinitionDataByType ``

## `` SmartObjectBlueprintFunctionLibrary:GetSlotEntranceOffsetAndRotation ``

Возвращает смещение и вращение входа для определённой аннотации входа в ячейке.
@param Definition Определение смарт-объекта для запроса
@param SlotIndex Индекс ячейки для запроса
@param EntranceIndex Индекс аннотации входа в ячейке (0 для первого входа)
@param OutOffset Смещение входа в локальном пространстве
@param OutRotation Поворот входа в локальном пространстве
@return True, если аннотация входа найдена по заданным индексам

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:GetSlotEntranceOffsetAndRotation ``

## `` SmartObjectBlueprintFunctionLibrary:GetSlotEntranceTransform ``

Возвращает преобразование входа (смещение и вращение в совокупности) для конкретной аннотации входа в ячейке.
Эквивалентно GetSlotEntranceOffsetAndRotation, но возвращает результат как единое FTransform.
@param Definition Определение смарт-объекта для запроса
@param SlotIndex Индекс запрашиваемой ячейки
@param EntranceIndex Индекс аннотации входа в ячейке (0 для первого входа)
@param OutTransform Преобразование входа в локальном пространстве (перенос из смещения, вращение из вращения, единичный масштаб)
@return Значение true, если аннотация входа найдена по указанным индексам

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:GetSlotEntranceTransform ``

## `` SmartObjectBlueprintFunctionLibrary:IsValidSmartObjectHandle ``

Возвращает значение "true", если данный дескриптор является допустимым

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:IsValidSmartObjectHandle ``

## `` SmartObjectBlueprintFunctionLibrary:IsValidSmartObjectSlotHandle ``

Возвращает значение true, если данный дескриптор ячейки смарт-объекта является допустимым.

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:IsValidSmartObjectSlotHandle ``

## `` SmartObjectBlueprintFunctionLibrary:MarkSmartObjectSlotAsClaimed ``

Помечает ячейку смарт-объекта из результата запроса как заявленную.
@param WorldContextObject Объект, используемый для получения SmartObjectSubsystem из связанного мира.
@param SlotHandle Дескриптор к ячейке смарт-объекта.
@param UserActor Актор, заявляющий смарт-объект
@param ClaimPriority Приоритет заявления; ячейку, заявленную с более низким приоритетом, можно заявить с более высоким приоритетом (если она ещё не используется с таким приоритетом).
@return Возвращает дескриптор, связывающий заявленный смарт-объект, его ячейку и идентификатор пользователя.

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:MarkSmartObjectSlotAsClaimed ``

## `` SmartObjectBlueprintFunctionLibrary:MarkSmartObjectSlotAsFree ``

Отмечает занятый или заявленный смарт-объект как свободный.
@param WorldContextObject Объект, используемый для получения SmartObjectSubsystem из связанного мира.
@param ClaimHandle Дескриптор заявленной ячейки, возвращаемый любым из методов заявки.
@return Возвращает сведения об успешном освобождении заявленного объекта

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:MarkSmartObjectSlotAsFree ``

## `` SmartObjectBlueprintFunctionLibrary:MarkSmartObjectSlotAsOccupied ``

Отмечает ранее заявленную ячейку смарт-объекта как занятую.
@param WorldContextObject Объект, используемый для получения SmartObjectSubsystem из связанного мира.
@param ClaimHandle Дескриптор заявленной ячейки, возвращаемый любым из методов заявки.
@param DefinitionClass Тип определения поведения, которое пользователь хочет использовать.
@return Возвращает базовый указатель на класс запрошенного определения поведения, связанного с ячейкой

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:MarkSmartObjectSlotAsOccupied ``

## `` SmartObjectBlueprintFunctionLibrary:NotEqual_SmartObjectHandleSmartObjectHandle ``

Возвращает true, если SmartObjectHandle A НЕ равно SmartObjectHandle B (A != B)

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:NotEqual_SmartObjectHandleSmartObjectHandle ``

## `` SmartObjectBlueprintFunctionLibrary:NotEqual_SmartObjectSlotHandleSmartObjectSlotHandle ``

Возвращает true, если SmartObjectSlotHandle A НЕ равно SmartObjectSlotHandle B (A != B)

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:NotEqual_SmartObjectSlotHandleSmartObjectSlotHandle ``

## `` SmartObjectBlueprintFunctionLibrary:RemoveMultipleSmartObjects ``

Удаляет из симуляции все смарт-объекты для нескольких акторов.
@param SmartObjectActors Акторы, содержащие смарт-объекты, которые нужно удалить из симуляции
@return Возвращает true, если запрошенная операция выполнена успешно, в противном случае возвращает false
@note Удаление смарт-объекта из симуляции прервёт активные взаимодействия. Если нужно просто
сделать объект недоступным для запросов, попробуйте использовать одну из функций SetSmartObjectEnabled для нормального
завершения активных взаимодействий.
@see См. SetSmartObjectEnabled, SetMultipleSmartObjectsEnabled

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:RemoveMultipleSmartObjects ``

## `` SmartObjectBlueprintFunctionLibrary:RemoveSmartObject ``

Удаляет из симуляции все смарт-объекты для актора.
@param SmartObjectActor Актор, содержащий смарт-объекты, которые нужно добавить или удалить из симуляции
@return Возвращает true, если запрошенная операция выполнена успешно, в противном случае возвращает false
@note Удаление смарт-объекта из симуляции прервёт активные взаимодействия. Если нужно просто
сделать объект недоступным для запросов, попробуйте использовать одну из функций SetSmartObjectEnabled для нормального
завершения активных взаимодействий.
@see См. SetSmartObjectEnabled, SetMultipleSmartObjectsEnabled

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:RemoveSmartObject ``

## `` SmartObjectBlueprintFunctionLibrary:SetMultipleSmartObjectsEnabled ``

Помечает все смарт-объекты для списка акторов как включённые или нет в соответствии со значением параметра \'bEnabled\'. Смарт-объект, помеченный как включённый, доступен для запросов.
@param SmartObjectActors Включить/выключить акторы, содержащие смарт-объекты
@param bEnabled Смарт-объекты должны (нужно добавить) или не должны (нужно удалить) быть в симуляции
@return Возвращает true, если все акторы были допустимыми и запрошенная операция выполнена успешно; в противном случае false
@note Отключение смарт-объекта не прервёт активные взаимодействия — оно просто
пометит объект как недоступный для новых запросов и передаст событие, которое может быть обработано
взаимодействующим агентом для более раннего выполнения. Если объект больше нет необходимости использовать
и взаимодействия прерваны, рассмотрите возможность использования одной из функций добавления/удаления объекта.
@see См. AddOrRemoveSmartObject, AddOrRemoveMultipleSmartObjects, AddSmartObject, AddMultipleSmartObjects, RemoveSmartObject, RemoveMultipleSmartObjects

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:SetMultipleSmartObjectsEnabled ``

## `` SmartObjectBlueprintFunctionLibrary:SetSmartObjectEnabled ``

Помечает все смарт-объекты для актора как включённые или нет в соответствии со значением параметра \'bEnabled\'. Смарт-объект, помеченный как включённый, доступен для запросов.
@param SmartObjectActor Включить/выключить актор, содержащий смарт-объекты
@param bEnabled Нужно ли включить смарт-объекты
@return Возвращает true, если запрошенная операция выполнена успешно; в противном случае false
@note Отключение смарт-объекта не прервёт активные взаимодействия — оно просто
пометит объект как недоступный для новых запросов и передаст событие, которое может быть обработано
взаимодействующим агентом для более раннего выполнения. Если объект больше нет необходимости использовать
и взаимодействия прерваны, рассмотрите возможность использования одной из функций добавления/удаления объекта.
@see См. AddOrRemoveSmartObject, AddOrRemoveMultipleSmartObjects, AddSmartObject, AddMultipleSmartObjects, RemoveSmartObject, RemoveMultipleSmartObjects

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:SetSmartObjectEnabled ``

## `` SmartObjectBlueprintFunctionLibrary:SmartObjectClaimHandle_Invalid ``

Возвращает дескриптор требования недействительного смарт-объекта.

`` /Script/SmartObjectsModule.SmartObjectBlueprintFunctionLibrary:SmartObjectClaimHandle_Invalid ``

## `` SmartObjectComponent:GetDefinition ``

@return Определение смарт-объекта с применёнными параметрами.

`` /Script/SmartObjectsModule.SmartObjectComponent:GetDefinition ``

## `` SmartObjectComponent:IsBoundToSimulation ``

Возвращает true, если компонент смарт-объекта зарегистрирован в подсистеме смарт-объектов. В зависимости от порядка обновления в некоторых случаях подсистема может получать состояние "включено" от компонента.

`` /Script/SmartObjectsModule.SmartObjectComponent:IsBoundToSimulation ``

## `` SmartObjectComponent:IsSmartObjectEnabled ``

Возвращает состояние включения смарт-объекта независимо от причины отключения.
@return True, если для связанного смарт-объекта задано состояние включения. В противном случае — false.

`` /Script/SmartObjectsModule.SmartObjectComponent:IsSmartObjectEnabled ``

## `` SmartObjectComponent:IsSmartObjectEnabledForReason ``

Возвращает состояние включения смарт-объекта по определённой причине.
@param ReasonTag Допустимый тег для проверки включения по определённой причине. Метод позволяет выявить недопустимость (например, по значению None).
@return True, если для связанного смарт-объекта задано состояние включения. В противном случае — false.

`` /Script/SmartObjectsModule.SmartObjectComponent:IsSmartObjectEnabledForReason ``

## `` SmartObjectComponent:K2_SetSmartObjectEnabled ``

Включает или отключает смарт-объект по используемой по умолчанию причине (т. е. в связи с игровым процессом).
@return Возвращает значение false, если не удалось изменить включённое состояние (т. е. если не зарегистрировано или отсутствует подсистема смарт-объектов).

`` /Script/SmartObjectsModule.SmartObjectComponent:K2_SetSmartObjectEnabled ``

## `` SmartObjectComponent:K2_SetSmartObjectEnabledForReason ``

Включает или отключает смарт-объект по указанной причине.
@param ReasonTag Действительный тег для указания причины изменения включённого состояния объекта. Метод проверит тег на допустимость (т. е. по значению None).
@param bEnabled Если true, включает смарт-объект, иначе — отключает.
@return Возвращает значение false, если не удалось изменить включённое состояние (т. е. если не зарегистрировано или отсутствует подсистема смарт-объектов).

`` /Script/SmartObjectsModule.SmartObjectComponent:K2_SetSmartObjectEnabledForReason ``

## `` SmartObjectComponent:SetDefinition ``

Задаёт определение смарт-объекта.

`` /Script/SmartObjectsModule.SmartObjectComponent:SetDefinition ``

## `` SmartObjectDefinition:GetActivityTags ``

Возвращает список тегов, описывающих действия, связанные с этим определением

`` /Script/SmartObjectsModule.SmartObjectDefinition:GetActivityTags ``

## `` SmartObjectDefinition:GetBounds ``

Вернуть границы, в пределах которых находятся все ячейки

`` /Script/SmartObjectsModule.SmartObjectDefinition:GetBounds ``

## `` SmartObjectDefinition:GetMutableSlot ``

@return Возвращает изменяемое определение ячейки, сохранённое с данным индексом

`` /Script/SmartObjectsModule.SmartObjectDefinition:GetMutableSlot ``

## `` SmartObjectDefinition:GetSlotActivityTags ``

Заполняет предоставленный GameplayTagContainer тегами активности, связанными с ячейкой, в соответствии с политикой объединения тегов.
@param SlotIndex     Индекс ячейки, для которой запрашиваются теги
@param OutActivityTags Контейнер тегов для заполнения тегами активности, связанными с ячейкой

`` /Script/SmartObjectsModule.SmartObjectDefinition:GetSlotActivityTags ``

## `` SmartObjectDefinition:GetSlotWorldTransform ``

Возвращает преобразование (в пространстве мира) заданного индекса ячейки.
@param OwnerTransform Преобразование (в пространстве мира) владельца ячейки.
@param SlotIndex Индекс в списке ячеек.
@return Преобразование (в пространстве мира) ячейки, связанной со SlotIndex или, если индекс недействителен, с OwnerTransform.
@note Метод работает при недействительных индексах ячеек.

`` /Script/SmartObjectsModule.SmartObjectDefinition:GetSlotWorldTransform ``

## `` SmartObjectDefinition:GetUserTagFilter ``

Возвращает значение запроса тегов для запуска пользовательских тегов, предоставляемых по запросу на одобрение этого определения

`` /Script/SmartObjectsModule.SmartObjectDefinition:GetUserTagFilter ``

## `` SmartObjectDefinition:GetUserTagsFilteringPolicy ``

Возвращает правила фильтрации тегов, которые должны применяться к пользовательским тегам в соответствии с этим определением

`` /Script/SmartObjectsModule.SmartObjectDefinition:GetUserTagsFilteringPolicy ``

## `` SmartObjectDefinition:IsValidSlotIndex ``

@return Возвращает значение true, если указанный индекс ячейки является допустимым.

`` /Script/SmartObjectsModule.SmartObjectDefinition:IsValidSlotIndex ``

## `` SmartObjectDefinition:SetUserTagFilter ``

Задаёт запрос тега для запуска пользовательских тегов, предоставленных по запросу на одобрение этого определения

`` /Script/SmartObjectsModule.SmartObjectDefinition:SetUserTagFilter ``

## `` SmartObjectPersistentCollection:ClearCollection ``

Удаляет все записи из коллекции.

`` /Script/SmartObjectsModule.SmartObjectPersistentCollection:ClearCollection ``

## `` SmartObjectPersistentCollection:RebuildCollection ``

Пересобрать записи в коллекции, используя все компоненты SmartObjectComponents, загруженные в данный момент на уровень.

`` /Script/SmartObjectsModule.SmartObjectPersistentCollection:RebuildCollection ``

## `` SmartObjectSubsystem:AddTagToInstance ``

Добавляет одиночный тег к экземпляру смарт-объекта, представленного заданным дескриптором.
@param Handle Дескриптор смарт-объекта.
@param Tag Тег, добавляемый к экземпляру смарт-объекта.

`` /Script/SmartObjectsModule.SmartObjectSubsystem:AddTagToInstance ``

## `` SmartObjectSubsystem:AddTagToSlot ``

Добавляет одиночный тег к ячейке смарт-объекта, представленного заданным дескриптором.
@param SlotHandle Дескриптор к ячейке смарт-объекта.
@param Tag Тег, добавляемый к ячейке смарт-объекта.

`` /Script/SmartObjectsModule.SmartObjectSubsystem:AddTagToSlot ``

## `` SmartObjectSubsystem:FindSmartObject ``

Пространственный поиск первой ячейки в диапазоне с учётом критериев запроса и условий выбора.
@param Request Параметры, определяющие область поиска и критерии
@param UserActor Актор, запрашивающий смарт-объект, который используется для оценки условий выбора
@return Первый действительный смарт-объект в диапазоне. Не самый близкий, а тот,
             который первым получается из разбиения пространства

`` /Script/SmartObjectsModule.SmartObjectSubsystem:FindSmartObject ``

## `` SmartObjectSubsystem:FindSmartObjects_BP ``

Функция схемы для пространственного поиска кандидатов ячейки в соответствии с критериями запроса и условиями выбора.
@param Request Параметры, определяющие область и критерии поиска
@param OutResults Список кандидатов ячейки со смарт-объектами
@param UserActor Актор, запрашивающий смарт-объект
@return Все допустимые смарт-объекты в диапазоне.

`` /Script/SmartObjectsModule.SmartObjectSubsystem:FindSmartObjects_BP ``

## `` SmartObjectSubsystem:GetAllSlots ``

Вернуть все ячейки заданного смарт-объекта.
@param Handle Дескриптор смарт-объекта.
@param OutSlots Все ячейки смарт-объекта

`` /Script/SmartObjectsModule.SmartObjectSubsystem:GetAllSlots ``

## `` SmartObjectSubsystem:GetBehaviorDefinition ``

Вернуть определение модели поведения для заданного типа из заявленного объекта.
@param ClaimHandle Дескриптор заявленной ячейки, возвращаемый любым из методов заявки.
@param DefinitionClass Тип определения модели поведения.
@return Базовый указатель класса запрошенного определения поведения, связанного с дескриптором slotClaim

`` /Script/SmartObjectsModule.SmartObjectSubsystem:GetBehaviorDefinition ``

## `` SmartObjectSubsystem:GetBehaviorDefinitionByRequestResult ``

Вернуть определение модели поведения для заданного типа из результата запроса.
@param RequestResult Результат запроса, возвращаемый любым методом поиска.
@param DefinitionClass Тип определения модели поведения.
@return Базовый указатель класса запрошенного определения поведения, связанного с результатом запроса

`` /Script/SmartObjectsModule.SmartObjectSubsystem:GetBehaviorDefinitionByRequestResult ``

## `` SmartObjectSubsystem:GetInstanceTags ``

Возвращает список тегов, связанных с экземпляром смарт-объекта, представленным заданным дескриптором.
@param Handle Дескриптор смарт-объекта.
@return Контейнер тегов, связанных с экземпляром смарт-объекта.

`` /Script/SmartObjectsModule.SmartObjectSubsystem:GetInstanceTags ``

## `` SmartObjectSubsystem:GetSlotLocation ``

Возвращает положение (в пространстве мира) ячейки, связанной с данным дескриптором заявки.
@param ClaimHandle Дескриптор заявленной ячейки, возвращаемый любым из методов заявки.
@param OutSlotLocation Положение (в пространстве мира) ячейки, связанной с ClaimHandle.
@return Возвращает статус нахождения и назначения местоположения "OutSlotLocation"

`` /Script/SmartObjectsModule.SmartObjectSubsystem:GetSlotLocation ``

## `` SmartObjectSubsystem:GetSlotState ``

Возвращает состояние заданного дескриптора ячейки смарт-объекта.

`` /Script/SmartObjectsModule.SmartObjectSubsystem:GetSlotState ``

## `` SmartObjectSubsystem:GetSlotTags ``

Возвращает список тегов, ассоциированных с ячейкой смарт-объекта, представленной заданным дескриптором.
@param SlotHandle Дескриптор к ячейке смарт-объекта.
@return Контейнер тегов, связанных с экземпляром смарт-объекта, либо пустой контейнер, если ячейка недействительна.

`` /Script/SmartObjectsModule.SmartObjectSubsystem:GetSlotTags ``

## `` SmartObjectSubsystem:GetSlotTransform ``

Возвращает преобразование (в пространстве мира) ячейки, связанной с данным дескриптором заявки.
@param ClaimHandle Дескриптор заявленной ячейки, возвращаемый любым из методов заявки.
@param OutSlotTransform Преобразование (в пространстве мира) ячейки, связанной с ClaimHandle.
@return Возвращает статус нахождения и назначения преобразования "OutSlotTransform"

`` /Script/SmartObjectsModule.SmartObjectSubsystem:GetSlotTransform ``

## `` SmartObjectSubsystem:GetSlotTransformFromRequestResult ``

Возвращает преобразование (в пространстве мира) ячейки, связанной с заданным RequestResult.
@param RequestResult Результат, возвращаемый любым из методов поиска смарт-объектов.
@param OutSlotTransform Преобразование (в пространстве мира) ячейки, связанной с RequestResult.
@return Возвращает статус нахождения и назначения преобразования "OutSlotTransform"

`` /Script/SmartObjectsModule.SmartObjectSubsystem:GetSlotTransformFromRequestResult ``

## `` SmartObjectSubsystem:GetSmartObjectComponent ``

Возвращает компонент, связанный с дескриптором заявки,
если он ещё доступен. В некоторых сценариях компонент может больше не существовать,
но данные его смарт-объекта могут существовать (например, при подгрузке)
@param ClaimHandle Дескриптор заявленной ячейки, возвращаемый любым из методов Claim.
@param TrySpawnActorIfDehydrated Указывает, если подсистеме следует попытаться создать актор или компонент,
       связанный со смарт-объектом, если он в данный момент принадлежит созданному экземпляру актора.
@return Возвращает указатель на USmartObjectComponent*, связанный с дескриптором.

`` /Script/SmartObjectsModule.SmartObjectSubsystem:GetSmartObjectComponent ``

## `` SmartObjectSubsystem:GetSmartObjectComponentByRequestResult ``

Возвращает компонент, связанный с заданным результатом запроса
В некоторых сценариях компонент может больше не существовать,
но данные его смарт-объекта могут существовать (например, при подгрузке)
@param Result Результат запроса, возвращаемый любым методом Find.
@param TrySpawnActorIfDehydrated Указывает, если подсистеме следует попытаться создать актор или компонент,
       связанный со смарт-объектом, если он в данный момент принадлежит созданному экземпляру актора.
@return Возвращает указатель на USmartObjectComponent*, связанный с дескриптором.

`` /Script/SmartObjectsModule.SmartObjectSubsystem:GetSmartObjectComponentByRequestResult ``

## `` SmartObjectSubsystem:IsEnabled ``

Возвращает состояние включения смарт-объекта, представленного данным дескриптором, независимо от причины отключения.
@param Handle Дескриптор смарт-объекта.
@return True, если связанный смарт-объект найден и для него задано состояние "включено". В противном случае — false.

`` /Script/SmartObjectsModule.SmartObjectSubsystem:IsEnabled ``

## `` SmartObjectSubsystem:IsEnabledForReason ``

Возвращает состояние включения смарт-объекта, представленного заданным дескриптором (по определённой причине).
@param Handle Дескриптор смарт-объекта.
@param ReasonTag Допустимый тег для проверки включения по определённой причине. Метод позволяет выявить недопустимость (например, по значению None).
@return True, если связанный смарт-объект найден и для него задано состояние "включено". В противном случае — false.

`` /Script/SmartObjectsModule.SmartObjectSubsystem:IsEnabledForReason ``

## `` SmartObjectSubsystem:RemoveTagFromInstance ``

Удаляет один тег из экземпляра смарт-объекта, представленного указанным дескриптором.
@param Handle Дескриптор смарт-объекта.
@param Tag Тег для удаления из экземпляра SmartObject.

`` /Script/SmartObjectsModule.SmartObjectSubsystem:RemoveTagFromInstance ``

## `` SmartObjectSubsystem:RemoveTagFromSlot ``

Удаляет один тег из ячейки смарт-объекта, представленной указанным дескриптором.
@param SlotHandle Дескриптор к ячейке смарт-объекта.
@param Tag Тег для удаления из ячейки смарт-объекта.
@return Принимает значение true при удалении тега.

`` /Script/SmartObjectsModule.SmartObjectSubsystem:RemoveTagFromSlot ``

## `` SmartObjectSubsystem:SetEnabled ``

Включает или отключает весь смарт-объект, представленный указанным дескриптором, в котором приведена причина по умолчанию (т. е. игровой процесс).
Делегат \'OnEvent\' транслируется с ESmartObjectChangeReason::OnEnabled/ESmartObjectChangeReason::OnDisabled при изменении состояния.
@param Handle Дескриптор смарт-объекта.
@param Enable Если true, смарт-объект включён, иначе — отключён.
@return Возвращает значение true, если связанный смарт-объект найден и для него задано желаемое состояние; иначе — false.

`` /Script/SmartObjectsModule.SmartObjectSubsystem:SetEnabled ``

## `` SmartObjectSubsystem:SetEnabledForReason ``

Включает или отключает весь смарт-объект, представленный указанным дескриптором, в котором используется приведённая причина.
Делегат \'OnEvent\' транслируется с ESmartObjectChangeReason::OnEnabled/ESmartObjectChangeReason::OnDisabled при изменении состояния.
@param Handle Дескриптор смарт-объекта.
@param ReasonTag Действительный тег для указания причины изменения включённого состояния объекта. Метод позволяет выявить недопустимость (например, по значению None).
@param Enable Если true, смарт-объект включён, иначе — отключён.
@return Возвращает значение true, если связанный смарт-объект найден и для него задано желаемое состояние; иначе — false.

`` /Script/SmartObjectsModule.SmartObjectSubsystem:SetEnabledForReason ``

## `` SmartObjectSubsystem:SetSlotEnabled ``

Включает или выключает ячейку смарт-объекта, представленную предоставленным дескриптором.
@param SlotHandle Дескриптор к ячейке смарт-объекта.
@param Enable Если true — включает ячейку, иначе — отключает.
@return Возвращает прежнее включённое состояние.

`` /Script/SmartObjectsModule.SmartObjectSubsystem:SetSlotEnabled ``

## `` SmartObjectTestingActor:DebugCleanupSubsystemRuntime ``

Может использоваться в мире редактора для очистки среды выполнения SmartObject после отладочной инициализации

`` /Script/SmartObjectsModule.SmartObjectTestingActor:DebugCleanupSubsystemRuntime ``

## `` SmartObjectTestingActor:DebugInitializeSubsystemRuntime ``

Может использоваться в мире редактора для инициализации среды выполнения SmartObject с запуском симуляции

`` /Script/SmartObjectsModule.SmartObjectTestingActor:DebugInitializeSubsystemRuntime ``

