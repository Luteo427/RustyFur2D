# DataprepCore

[Все модули](README.md)

## `` DataprepActionAsset:Execute ``

Выполнить действие в отношении определённого набора объектов
@param Objects Объекты, на которые распространяется действие

`` /Script/DataprepCore.DataprepActionAsset:Execute ``

## `` DataprepBoolFetcher:Fetch ``

Эта функция вызывается при выполнении инструмента доставки.
Эту функцию нужно переопределить при определении инструмента доставки в схеме Blueprint.
@param Object Объект, из которого инструмент доставки должен попытаться извлечь логическое значение
@param bOutFetchSucceded Если инструменту доставки удалось извлечь логическое значение из объекта, этому логическому значению должно быть присвоено значение true
@return Доставляемое логическое значение

`` /Script/DataprepCore.DataprepBoolFetcher:Fetch ``

## `` DataprepContentConsumer:SetLevelName ``

Задаёт название уровня, на который потребитель должен при необходимости переместить объекты.
@param InLevelName : новое имя уровня потребителя.
@param OutFailureReason : строка, объясняющая причину сбоя при задании имени уровня
@return Возвращает true, если имя было успешно задано
@remark если InLevelName пусто или совпадает с \'текущим\' (без учёта регистра), изменения не требуются

`` /Script/DataprepCore.DataprepContentConsumer:SetLevelName ``

## `` DataprepContentConsumer:SetLevelNameAutomated ``

Задаёт название уровня, на который потребитель должен при необходимости переместить объекты.
В этой версии не извлекается никакой интерфейс
@param InLevelName : новое имя уровня потребителя.
@param OutFailureReason : строка, объясняющая причину сбоя при задании имени уровня
@return Возвращает true, если имя было успешно задано
@remark если InLevelName пусто или совпадает с \'текущим\' (без учёта регистра), изменения не требуются

`` /Script/DataprepCore.DataprepContentConsumer:SetLevelNameAutomated ``

## `` DataprepContentConsumer:SetTargetContentFolder ``

Задаёт путь к пакету, в который потребитель должен при необходимости переместить ресурсы.
Обычно данный путь к пакету заменяется временным путём, по которому находятся ресурсы
@param InTargetContentFolder : Путь к пакету для сохранения любых ресурсов
@param OutFailureReason : Строка, объясняющая причину сбоя при задании целевой папки с контентом
@return Возвращает true, если присвоение прошло успешно, в противном случае false
@remark если InPackagePath пуст, используется путь к пакету потребителя

`` /Script/DataprepCore.DataprepContentConsumer:SetTargetContentFolder ``

## `` DataprepContentConsumer:SetTargetContentFolderAutomated ``

Задаёт путь к пакету, в который потребитель должен при необходимости переместить ресурсы.
В этой версии не извлекается никакой интерфейс
Обычно данный путь к пакету заменяется временным путём, по которому находятся ресурсы
@param InTargetContentFolder : Путь к пакету для сохранения любых ресурсов
@param OutFailureReason : Строка, объясняющая причину сбоя при задании целевой папки с контентом
@return Возвращает true, если присвоение прошло успешно, в противном случае false
@remark если InPackagePath пуст, используется путь к пакету потребителя

`` /Script/DataprepCore.DataprepContentConsumer:SetTargetContentFolderAutomated ``

## `` DataprepEditingOperation:AddAsset ``

Копировать и добавить ресурс в рабочий набор Dataprep и действия
@param Asset                 Если установлено ненулевое значение, ресурс будет копироваться
@param AssetName             Название создаваемого ресурса. Перед присвоением ресурсу названия будет проверен и устранён конфликт имён
@returns                             Возвращает созданный ресурс

`` /Script/DataprepCore.DataprepEditingOperation:AddAsset ``

## `` DataprepEditingOperation:CreateActor ``

Добавить актор в переходный мир Dataprep и рабочий набор действий
@param ActorClass    Класс создаваемого актора
@param ActorName             Название создаваемого актора. Перед присвоением ресурсу названия будет проведена проверка на конфликт имён
@returns                             Возвращает новый созданный актор

`` /Script/DataprepCore.DataprepEditingOperation:CreateActor ``

## `` DataprepEditingOperation:CreateAsset ``

Создать и добавить ресурс в рабочий набор Dataprep и действия
@param AssetClass    Если ресурс имеет нулевое значение, ресурс заданного класса будет возвращён
@param AssetName             Название ресурса для создания. Перед присвоением ресурсу названия будет проверен и устранён конфликт имён
@returns                             Возвращает созданный ресурс

`` /Script/DataprepCore.DataprepEditingOperation:CreateAsset ``

## `` DataprepEditingOperation:DeleteObject ``

Удаляет объект из рабочего набора Dataprep
@param Object                Удаляемый объект
@remark      Удаление объекта откладывается. Однако если объект не является ресурсом,
 он удаляется из переходного мира Dataprep. Если объект является ресурсом, он перемещается в переходный пакет и
 никаких действий по очистке объектов, ссылающихся на этот ресурс, не выполняется.
@remark      После выполнения объект не будет доступен ни для одной последующей операции в конвейере Dataprep.

`` /Script/DataprepCore.DataprepEditingOperation:DeleteObject ``

## `` DataprepEditingOperation:DeleteObjects ``

Удаляет массив объектов из рабочего набора Dataprep и действия
@param Objects               Удаляемый массив объектов
@remark      Удаление объекта откладывается. Однако если объект не является ресурсом,
 он удаляется из переходного мира Dataprep. Если объект является ресурсом, он перемещается в переходный пакет и
 никаких действий по очистке объектов, ссылающихся на этот ресурс, не выполняется.
@remark      После выполнения объект не будет доступен ни для одной последующей операции в конвейере Dataprep.

`` /Script/DataprepCore.DataprepEditingOperation:DeleteObjects ``

## `` DataprepEditingOperation:RemoveObject ``

Удалить объект из рабочего набора Dataprep и (или) действия
@param Object                        Объект, удаляемый из рабочего набора
@param bLocalContext         Если true, объект удаляется из текущего рабочего набора.
                                                     Объект не будет доступен ни для одной последующей операции, использующей текущий контекст.
                                                     Если false, объект удаляется из рабочего набора Dataprep.
                                                     Объект не будет доступен ни для одной последующей операции в конвейере Dataprep.

`` /Script/DataprepCore.DataprepEditingOperation:RemoveObject ``

## `` DataprepEditingOperation:RemoveObjects ``

Удалить массив объектов из рабочего набора Dataprep и (или) действия
@param Object                        Массив объектов, удаляемый из рабочего набора
@param bLocalContext         Если true, объект удаляется из текущего рабочего набора.
                                                     Объект не будет доступен ни для одной последующей операции, использующей текущий контекст.
                                                     Если false, объект удаляется из рабочего набора Dataprep.
                                                     Объект не будет доступен ни для одной последующей операции в конвейере Dataprep.

`` /Script/DataprepCore.DataprepEditingOperation:RemoveObjects ``

## `` DataprepFetcher:GetAdditionalKeyword ``

Разрешает добавлять больше ключевых слов при поиске инструмента доставки пользователем в интерфейсе.

`` /Script/DataprepCore.DataprepFetcher:GetAdditionalKeyword ``

## `` DataprepFetcher:GetDisplayFetcherName ``

Позволяет изменить название инструмента доставки для интерфейса, если это необходимо.

`` /Script/DataprepCore.DataprepFetcher:GetDisplayFetcherName ``

## `` DataprepFetcher:GetNodeDisplayFetcherName ``

Название, отображаемое в заголовке узла.

`` /Script/DataprepCore.DataprepFetcher:GetNodeDisplayFetcherName ``

## `` DataprepFetcher:GetTooltipText ``

Позволяет изменить подсказку инструмента доставки для интерфейса, если это необходимо.

`` /Script/DataprepCore.DataprepFetcher:GetTooltipText ``

## `` DataprepFilterNoFetcher:GetAdditionalKeyword ``

Разрешает добавлять больше ключевых слов при поиске фильтра пользователем в интерфейсе.

`` /Script/DataprepCore.DataprepFilterNoFetcher:GetAdditionalKeyword ``

## `` DataprepFilterNoFetcher:GetDisplayFilterName ``

Позволяет изменить название фильтра для интерфейса, если это необходимо.

`` /Script/DataprepCore.DataprepFilterNoFetcher:GetDisplayFilterName ``

## `` DataprepFilterNoFetcher:GetNodeDisplayFilterName ``

Название, отображаемое в заголовке узла.

`` /Script/DataprepCore.DataprepFilterNoFetcher:GetNodeDisplayFilterName ``

## `` DataprepFilterNoFetcher:GetTooltipText ``

Позволяет изменить подсказку фильтра для интерфейса, если это необходимо.

`` /Script/DataprepCore.DataprepFilterNoFetcher:GetTooltipText ``

## `` DataprepFloatFetcher:Fetch ``

Эта функция вызывается при выполнении инструмента доставки.
Эту функцию нужно переопределить при определении инструмента доставки в схеме Blueprint.
@param Object Объект, из которого инструмент доставки должен попытаться извлечь число с плавающей запятой
@param bOutFetchSucceded Если инструменту доставки удалось извлечь число с плавающей запятой из объекта, этому логическому значению должно быть присвоено значение true
@return Доставляемое число с плавающей запятой

`` /Script/DataprepCore.DataprepFloatFetcher:Fetch ``

## `` DataprepIntegerFetcher:Fetch ``

Эта функция вызывается при выполнении инструмента доставки.
Эту функцию нужно переопределить при определении инструмента доставки в схеме Blueprint.
@param Object Объект, из которого инструмент доставки должен попытаться извлечь число с плавающей запятой
@param bOutFetchSucceded Если инструменту доставки удалось извлечь число с плавающей запятой из объекта, этому логическому значению должно быть присвоено значение true
@return Доставляемое число с плавающей запятой

`` /Script/DataprepCore.DataprepIntegerFetcher:Fetch ``

## `` DataprepOperation:AssetsModified ``

Указывает на изменение массива ресурсов во время выполнения операции. Важно использовать эту функцию,
если изменения, вносимые в ресурсы, влияют на их внешний вид
@param Assets                        Массив изменившихся ресурсов

`` /Script/DataprepCore.DataprepOperation:AssetsModified ``

## `` DataprepOperation:BeginWork ``

Уведомляет о начале новой работы, о которой нужно сообщить
@param InDescription         Текст, описывающий предстоящую работу
@param InAmountOfWork        Общий ожидаемый объем работы

`` /Script/DataprepCore.DataprepOperation:BeginWork ``

## `` DataprepOperation:EndWork ``

Обозначает завершение работы

`` /Script/DataprepCore.DataprepOperation:EndWork ``

## `` DataprepOperation:Execute ``

Выполнить операцию
@param InObjects Объекты, затрагиваемые операцией

`` /Script/DataprepCore.DataprepOperation:Execute ``

## `` DataprepOperation:GetAdditionalKeyword ``

Разрешает добавлять больше ключевых слов при поиске инструмента доставки пользователем в интерфейсе.

`` /Script/DataprepCore.DataprepOperation:GetAdditionalKeyword ``

## `` DataprepOperation:GetCategory ``

Позволяет изменить подсказку инструмента доставки для интерфейса, если это необходимо.

`` /Script/DataprepCore.DataprepOperation:GetCategory ``

## `` DataprepOperation:GetDisplayOperationName ``

Позволяет изменить название инструмента доставки для интерфейса, если это необходимо.

`` /Script/DataprepCore.DataprepOperation:GetDisplayOperationName ``

## `` DataprepOperation:GetTooltip ``

Позволяет изменить подсказку инструмента доставки для интерфейса, если это необходимо.

`` /Script/DataprepCore.DataprepOperation:GetTooltip ``

## `` DataprepOperation:LogError ``

Добавить ошибку в журнал
@param InLogText Текст для добавления в журнал

`` /Script/DataprepCore.DataprepOperation:LogError ``

## `` DataprepOperation:LogInfo ``

Добавить информацию в журнал
@param InLogText Текст для добавления в журнал

`` /Script/DataprepCore.DataprepOperation:LogInfo ``

## `` DataprepOperation:LogWarning ``

Добавить предупреждение в журнал
@param InLogText Текст для добавления в журнал

`` /Script/DataprepCore.DataprepOperation:LogWarning ``

## `` DataprepOperation:OnExecution ``

Эта функция вызывается при выполнении операции.
При задании операции в Blueprint или Python эту функцию необходимо переопределить.
@param InContext Контекст содержит данные, над которыми будет производиться операция.

`` /Script/DataprepCore.DataprepOperation:OnExecution ``

## `` DataprepOperation:ReportProgress ``

Отчёт о прогнозируемом ходе выполнения текущего задания
@param IncrementOfWork       Прогнозируемый ход выполнения до следующего вызова
@param InMessage                     Сообщение для отображения рядом с отчётом о ходе выполнения

`` /Script/DataprepCore.DataprepOperation:ReportProgress ``

## `` DataprepRecipe:GetActors ``

НЕ ПОДДЕРЖИВАЕТСЯ
Возвращает всех акторов, которые содержатся в прикреплённом мире

`` /Script/DataprepCore.DataprepRecipe:GetActors ``

## `` DataprepRecipe:GetAssets ``

НЕ ПОДДЕРЖИВАЕТСЯ
Возвращает все допустимые ресурсы, содержащиеся в прикреплённом мире

`` /Script/DataprepCore.DataprepRecipe:GetAssets ``

## `` DataprepRecipe:TriggerPipelineTraversal ``

УСТАРЕЛО
Функция запуска выполнения конвейера
Для её запуска узел события, связанный с этой функцией, должен находиться в графе конвейера.

`` /Script/DataprepCore.DataprepRecipe:TriggerPipelineTraversal ``

## `` DataprepSelectionTransform:Execute ``

Выполнить преобразование
@param InObjects Входные объекты, над которыми будет производиться преобразование
@param OutObjects Объекты, полученные в результате преобразования

`` /Script/DataprepCore.DataprepSelectionTransform:Execute ``

## `` DataprepSelectionTransform:GetAdditionalKeyword ``

Разрешает добавлять больше ключевых слов при поиске инструмента доставки пользователем в интерфейсе.

`` /Script/DataprepCore.DataprepSelectionTransform:GetAdditionalKeyword ``

## `` DataprepSelectionTransform:GetCategory ``

Позволяет изменить категорию инструмента преобразования для интерфейса, если это необходимо.

`` /Script/DataprepCore.DataprepSelectionTransform:GetCategory ``

## `` DataprepSelectionTransform:GetDisplayTransformName ``

Позволяет изменить название преобразования для интерфейса, если это необходимо.

`` /Script/DataprepCore.DataprepSelectionTransform:GetDisplayTransformName ``

## `` DataprepSelectionTransform:GetTooltip ``

Позволяет изменить подсказку инструмента преобразования для интерфейса, если это необходимо.

`` /Script/DataprepCore.DataprepSelectionTransform:GetTooltip ``

## `` DataprepSelectionTransform:OnExecution ``

Эта функция вызывается при выполнении преобразования.
При задании преобразования в Blueprint или Python эту функцию необходимо переопределить.
@param InObjects Входные объекты, над которыми будет производиться преобразование
@param OutObjects Объекты, полученные в результате преобразования

`` /Script/DataprepCore.DataprepSelectionTransform:OnExecution ``

## `` DataprepStringFetcher:Fetch ``

Эта функция вызывается при выполнении инструмента доставки.
Эту функцию нужно переопределить при определении инструмента доставки в схеме Blueprint.
@param Object Объект, из которого инструмент доставки должен попытаться извлечь строку
@param bOutFetchSucceded Если инструменту доставки удалось извлечь строку из объекта, этому логическому значению должно быть присвоено значение true
@return Доставляемая строка

`` /Script/DataprepCore.DataprepStringFetcher:Fetch ``

## `` DataprepStringsArrayFetcher:Fetch ``

Эта функция вызывается при выполнении инструмента доставки.
Эту функцию нужно переопределить при определении инструмента доставки в схеме Blueprint.
@param Object Объект, из которого инструмент доставки должен попытаться извлечь строку
@param bOutFetchSucceded Если инструменту доставки удалось извлечь строку из объекта, этому логическому значению должно быть присвоено значение true
@return Доставляемая строка

`` /Script/DataprepCore.DataprepStringsArrayFetcher:Fetch ``

