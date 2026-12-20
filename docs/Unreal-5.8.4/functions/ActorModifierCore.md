# ActorModifierCore

[Все модули](README.md)

## `` ActorModifierCoreBlueprintBase:FlagModifierDirty ``

Пометить этот модификатор для обновления после изменения значения свойства

`` /Script/ActorModifierCore.ActorModifierCoreBlueprintBase:FlagModifierDirty ``

## `` ActorModifierCoreBlueprintBase:OnModifierAddedEvent ``

Вызывается, когда этот модификатор добавлен в стек на акторе

`` /Script/ActorModifierCore.ActorModifierCoreBlueprintBase:OnModifierAddedEvent ``

## `` ActorModifierCoreBlueprintBase:OnModifierApplyEvent ``

Вызывается для применения настраиваемого действия к актору

`` /Script/ActorModifierCore.ActorModifierCoreBlueprintBase:OnModifierApplyEvent ``

## `` ActorModifierCoreBlueprintBase:OnModifierDisabledEvent ``

Вызывается, когда этот модификатор отключён

`` /Script/ActorModifierCore.ActorModifierCoreBlueprintBase:OnModifierDisabledEvent ``

## `` ActorModifierCoreBlueprintBase:OnModifierEnabledEvent ``

Вызывается, когда этот модификатор включён

`` /Script/ActorModifierCore.ActorModifierCoreBlueprintBase:OnModifierEnabledEvent ``

## `` ActorModifierCoreBlueprintBase:OnModifierRemovedEvent ``

Вызывается, когда этот модификатор удалён из стека на акторе

`` /Script/ActorModifierCore.ActorModifierCoreBlueprintBase:OnModifierRemovedEvent ``

## `` ActorModifierCoreBlueprintBase:OnModifierReplacedEvent ``

Вызывается при перекомпиляции модификатора и его замене в стеке

`` /Script/ActorModifierCore.ActorModifierCoreBlueprintBase:OnModifierReplacedEvent ``

## `` ActorModifierCoreBlueprintBase:OnModifierRestoreStateEvent ``

Вызывается для восстановления этих действий модификатора с актором

`` /Script/ActorModifierCore.ActorModifierCoreBlueprintBase:OnModifierRestoreStateEvent ``

## `` ActorModifierCoreBlueprintBase:OnModifierSaveStateEvent ``

Вызывается до применения к актору этого модификатора, чтобы сохранить все актуальные состояния

`` /Script/ActorModifierCore.ActorModifierCoreBlueprintBase:OnModifierSaveStateEvent ``

## `` ActorModifierCoreBlueprintBase:OnModifierSetupEvent ``

Вызывается один раз для настройки метаданных модификатора

`` /Script/ActorModifierCore.ActorModifierCoreBlueprintBase:OnModifierSetupEvent ``

## `` ActorModifierCoreLibrary:AddModifierMetadataDependency ``

Добавляет зависимость метаданных модификатора для этого модификатора
@param InMetadata Используемые метаданные модификатора
@param InModifierClass Добавляемая зависимость модификатора
@return Метаданные модификатора для цепочки операций

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:AddModifierMetadataDependency ``

## `` ActorModifierCoreLibrary:CloneModifier ``

Клонирует существующий модификатор в стек модификаторов
@param InModifierStack Стек модификаторов, используемый для операции
@param InOperation Данные для этой операции
@param OutNewModifier [Вывод] Новый созданный модификатор
@return Принимает значение true при возврате допустимого модификатора

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:CloneModifier ``

## `` ActorModifierCoreLibrary:ContainsModifier ``

Проверяет наличие модификатора в стеке
@param InModifierStack Стек модификаторов для поиска
@param InModifier Модификатор для поиска
@return Принимает значение true, если модификатор в стеке есть

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:ContainsModifier ``

## `` ActorModifierCoreLibrary:EnableModifier ``

Устанавливает состояние существующего модификатора
@param InModifier Используемые для операции модификатор
@param bInState Новое состояние для модификатора
@return Принимает значение true, если операция выполнена успешно

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:EnableModifier ``

## `` ActorModifierCoreLibrary:FindModifierByClass ``

Возвращает первый модификатор заданного класса в стеке
@param InModifierStack Стек модификаторов для поиска
@param InModifierClass Класс модификатора для поиска
@return Возвращает модификатор заданного класса, если есть.

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:FindModifierByClass ``

## `` ActorModifierCoreLibrary:FindModifierByName ``

Возвращает первый модификатор с заданным именем в стеке
@param InModifierStack Стек модификаторов для поиска
@param InModifierClass Имя модификатора для поиска
@return Возвращает модификатор с заданным именем, если есть.

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:FindModifierByName ``

## `` ActorModifierCoreLibrary:FindModifierStack ``

Извлекает стек модификаторов или создаёт его, если ничего не найдено
@param InActor Актор, из которого нужно получить стек модификаторов
@param OutModifierStack [Вывод] Стек модификаторов для этого актора
@param bInCreateIfNone Необходимо или нет создавать стек модификаторов, если ничего не будет найдено
@return Принимает значение true при возврате допустимого стека модификаторов

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:FindModifierStack ``

## `` ActorModifierCoreLibrary:FindModifiersByClass ``

Находит все модификаторы заданного класса в стеке
@param InModifierStack Стек модификаторов для поиска
@param InModifierClass Класс модификаторов для поиска
@return Возвращает модификаторы заданного класса, если есть.

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:FindModifiersByClass ``

## `` ActorModifierCoreLibrary:FindModifiersByName ``

Находит все модификаторы с заданным именем в стеке
@param InModifierStack Стек модификаторов для поиска
@param InModifierClass Имя модификатора для поиска
@return Возвращает модификаторы с заданным именем, если есть.

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:FindModifiersByName ``

## `` ActorModifierCoreLibrary:GetAvailableModifiers ``

Получает все доступные зарегистрированные классы модификаторов
@param OutAvailableModifierClasses [Вывод] Зарегистрированные и доступные для использования классы модификаторов
@return true, если операция была завершена успешно

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:GetAvailableModifiers ``

## `` ActorModifierCoreLibrary:GetDependentModifiers ``

Получает все модификаторы, найденные после этого, которые зависят от данного модификатора
@param InModifier Модификатор, который требуется другим
@param OutModifiers [Вывод] Зависимые модификаторы, требующие модификатора
@return true, если операция прошла успешно

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:GetDependentModifiers ``

## `` ActorModifierCoreLibrary:GetModifierActor ``

Получает актора, изменённого модификатором
@param InModifier Модификатор, из которого выполняется чтение
@param OutModifiedActor [Вывод] Актор, изменённый этим модификатором
@return true, если возвращается допустимый актор

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:GetModifierActor ``

## `` ActorModifierCoreLibrary:GetModifierCategories ``

Получает доступные категории модификаторов
@param OutModifierCategories [Вывод] Зарегистрированные категории модификаторов
@return true, если операция прошла успешно

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:GetModifierCategories ``

## `` ActorModifierCoreLibrary:GetModifierCategory ``

Получает категорию модификатора для существующего модификатора
@param InModifier Модификатор, из которого выполняется чтение
@param OutModifierCategory [Вывод] Категория модификатора
@return true, если возвращается допустимая категория

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:GetModifierCategory ``

## `` ActorModifierCoreLibrary:GetModifierCategoryByClass ``

Получает категорию модификатора из класса модификатора
@param InModifierClass Класс модификатора для определения категории
@param OutModifierCategory [Вывод] Категория модификатора
@return Принимает значение true, если возвращена допустимая категория

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:GetModifierCategoryByClass ``

## `` ActorModifierCoreLibrary:GetModifierClass ``

Получает класс модификатора из названия модификатора
@param InModifierName Преобразуемое название модификатора
@param OutModifierClass [Вывод] Класс модификатора, соответствующий названию
@return Принимает значение true, если операция прошла успешно

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:GetModifierClass ``

## `` ActorModifierCoreLibrary:GetModifierName ``

Получает название модификатора существующего модификатора
@param InModifier Модификатор, из которого выполняется чтение
@param OutModifierName [Вывод] Название модификатора
@return true, если возвращено допустимое название

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:GetModifierName ``

## `` ActorModifierCoreLibrary:GetModifierNameByClass ``

Получает название модификатора из класса модификатора
@param InModifierClass Класс модификатора для преобразования названия
@param OutModifierName [Вывод] Название модификатора
@return Принимает значение true, если возвращено допустимое название

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:GetModifierNameByClass ``

## `` ActorModifierCoreLibrary:GetModifierStack ``

Получает стек модификаторов, в котором находится этот модификатор
@param InModifier Модификатор для чтения
@param OutModifierStack [Вывод] Стек модификаторов, к которому принадлежит этот модификатор
@return true, если возвращается допустимый стек

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:GetModifierStack ``

## `` ActorModifierCoreLibrary:GetModifiersByCategory ``

Получает классы модификаторов по категории
@param InCategory Категория модификатора для сопоставления
@param OutSupportedModifierClasses [Вывод] Классы модификаторов, соответствующие категории
@return true, если операция прошла успешно

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:GetModifiersByCategory ``

## `` ActorModifierCoreLibrary:GetRequiredModifiers ``

Получает все модификаторы, найденные до этого модификатора, которые необходимы для данного модификатора
@param InModifier Модификатор, для которого требуются другие модификаторы
@param OutModifiers [Вывод] Необходимые модификаторы для использования этого модификатора
@return true, если операция прошла успешно

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:GetRequiredModifiers ``

## `` ActorModifierCoreLibrary:GetStackModifiers ``

Извлекает все модификаторы из стека модификаторов
@param InModifierStack Стек модификаторов для чтения
@param OutModifiers [Вывод] Модификаторы, содержащиеся в стеке
@return true, если операция прошла успешно

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:GetStackModifiers ``

## `` ActorModifierCoreLibrary:GetSupportedModifiers ``

Получить все классы модификаторов, поддерживаемые этим актором в определённой позиции
@param InActor Актор для проверки совместимости
@param OutSupportedModifierClasses [Вывод] Доступные классы модификаторов
@param InContextPosition Позиция контекста для вставки модификатора
@param InContextModifier Модификатор контекста для вставки
@return true, если операция прошла успешно

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:GetSupportedModifiers ``

## `` ActorModifierCoreLibrary:InsertModifier ``

Создаёт и вставляет новый модификатор в стек модификаторов
@param InModifierStack Стек модификаторов, используемый для операции
@param InOperation Данные для этой операции
@param OutNewModifier [Вывод] Новый созданный модификатор
@return True при возврате допустимого модификатора

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:InsertModifier ``

## `` ActorModifierCoreLibrary:IsModifierEnabled ``

Проверяет состояние существующего модификатора
@param InModifier Модификатор, из которого выполняется чтение
@param bOutEnabled Состояние, активируемое модификатором
@return true, если операция выполнена успешно

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:IsModifierEnabled ``

## `` ActorModifierCoreLibrary:MarkModifierDirty ``

Помечает модификатор как несохранённый
@param InModifier Модификатор, помечаемый как несохранённый

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:MarkModifierDirty ``

## `` ActorModifierCoreLibrary:MoveModifier ``

Перемещает существующий модификатор в стек модификаторов
@param InModifierStack Стек модификаторов, используемый для операции
@param InOperation Данные для этой операции
@return Возвращает true при успешном выполнении операции

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:MoveModifier ``

## `` ActorModifierCoreLibrary:RemoveModifier ``

Удаляет существующий модификатор из стека модификаторов
@param InModifierStack Стек модификаторов, используемый для операции
@param InOperation Данные для этой операции
@return Возвращает true при успешном выполнении операции

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:RemoveModifier ``

## `` ActorModifierCoreLibrary:SetModifierMetadataCategory ``

Задаёт категорию метаданных модификатора
@param InMetadata Используемые метаданные модификатора
@param InCategory Задаваемая категория модификатора
@return Метаданные модификатора для цепочки операций

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:SetModifierMetadataCategory ``

## `` ActorModifierCoreLibrary:SetModifierMetadataCompatibilityRule ``

Задаёт правило совместимости метаданных модификатора
@param InMetadata Используемые метаданные модификатора
@param InDelegate Задаваемое правило для модификатора
@return Метаданные модификатора для цепочки операций

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:SetModifierMetadataCompatibilityRule ``

## `` ActorModifierCoreLibrary:SetModifierMetadataDescription ``

Задаёт описание метаданных модификатора (ТОЛЬКО В РЕДАКТОРЕ)
@param InMetadata Используемые метаданные модификатора
@param InDescription Задаваемое описание модификатора
@return Метаданные модификатора для цепочки операций

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:SetModifierMetadataDescription ``

## `` ActorModifierCoreLibrary:SetModifierMetadataDisplayName ``

Задаёт отображаемое название метаданных модификатора (ТОЛЬКО В РЕДАКТОРЕ)
@param InMetadata Используемые метаданные модификатора
@param InName Задаваемое название модификатора
@return Метаданные модификатора для цепочки операций

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:SetModifierMetadataDisplayName ``

## `` ActorModifierCoreLibrary:SetModifierMetadataName ``

Задаёт название метаданных модификатора
@param InMetadata Используемые метаданные модификатора
@param InName Задаваемое название модификатора
@return Метаданные модификатора для цепочки операций

`` /Script/ActorModifierCore.ActorModifierCoreLibrary:SetModifierMetadataName ``

## `` ActorModifierCoreSharedActor:OnActorDestroyed ``

Вызывается при уничтожении актора

`` /Script/ActorModifierCore.ActorModifierCoreSharedActor:OnActorDestroyed ``

