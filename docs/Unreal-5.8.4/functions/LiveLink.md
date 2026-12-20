# LiveLink

[Все модули](README.md)

## `` LiveLinkBlueprintLibrary:ChildCount ``

Возвращает количество дочерних элементов для указанного преобразования LiveLink

`` /Script/LiveLink.LiveLinkBlueprintLibrary:ChildCount ``

## `` LiveLinkBlueprintLibrary:ComponentSpaceTransform ``

Возвращает значение преобразования в пространстве корневого движения для указанного преобразования LiveLink

`` /Script/LiveLink.LiveLinkBlueprintLibrary:ComponentSpaceTransform ``

## `` LiveLinkBlueprintLibrary:EvaluateLiveLinkFrameAtSceneTime ``

Получает кадр субъект для специфической рои в указанное время сцены (временной код).
Временной код должен соответствовать той же частоте кадров, что и временной код движка.
Вывод рассчитывается с учётом роли

`` /Script/LiveLink.LiveLinkBlueprintLibrary:EvaluateLiveLinkFrameAtSceneTime ``

## `` LiveLinkBlueprintLibrary:EvaluateLiveLinkFrameAtWorldTimeOffset ``

Доставляет кадр субъекта для определённой роли со смещением от текущего времени приложения. Вывод рассчитывается с учётом роли

`` /Script/LiveLink.LiveLinkBlueprintLibrary:EvaluateLiveLinkFrameAtWorldTimeOffset ``

## `` LiveLinkBlueprintLibrary:EvaluateLiveLinkFrameWithSpecificRole ``

Доставляет рамку субъекта для определённой роли. Вывод рассчитывается с учётом роли

`` /Script/LiveLink.LiveLinkBlueprintLibrary:EvaluateLiveLinkFrameWithSpecificRole ``

## `` LiveLinkBlueprintLibrary:GetAnimationFrameData ``

Возвращает данные кадра субъекта, хранящиеся в кадре субъекта. Возвращает false, если допустимые данные не найдены.

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetAnimationFrameData ``

## `` LiveLinkBlueprintLibrary:GetAnimationStaticData ``

Возвращает статичные данные субъекта, хранящиеся в кадре субъекта. Возвращает false, если допустимые данные не найдены.

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetAnimationStaticData ``

## `` LiveLinkBlueprintLibrary:GetBasicData ``

Возвращает базовую структуру субъекта, хранящуюся в кадре субъекта

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetBasicData ``

## `` LiveLinkBlueprintLibrary:GetChildren ``

Возвращает массив дочерних преобразований Live Link для указанного преобразования Live Link

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetChildren ``

## `` LiveLinkBlueprintLibrary:GetCurves ``

Возвращает кривые значений с плавающей запятой, хранящиеся в кадре субъекта в виде карты

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetCurves ``

## `` LiveLinkBlueprintLibrary:GetLiveLinkEnabledSubjectNames ``

Получить список всех включённых названий субъекта

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetLiveLinkEnabledSubjectNames ``

## `` LiveLinkBlueprintLibrary:GetLiveLinkSubjectRole ``

Получает роль субъекта с указанным именем

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetLiveLinkSubjectRole ``

## `` LiveLinkBlueprintLibrary:GetLiveLinkSubjectState ``

Возвращает состояние субъекта с данным названием.

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetLiveLinkSubjectState ``

## `` LiveLinkBlueprintLibrary:GetLiveLinkSubjects ``

Получить список всех субъектов

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetLiveLinkSubjects ``

## `` LiveLinkBlueprintLibrary:GetMetadata ``

Возвращает структуру метаданных субъекта, хранящуюся в кадре субъекта

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetMetadata ``

## `` LiveLinkBlueprintLibrary:GetParent ``

Возвращает родительское преобразование Live Link (если существует), либо преобразование идентификатора, если родительские элементы отсутствуют

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetParent ``

## `` LiveLinkBlueprintLibrary:GetPropertyValue ``

Возвращает значение свойства, хранящееся в кадре субъекта

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetPropertyValue ``

## `` LiveLinkBlueprintLibrary:GetRootTransform ``

Возвращает корневое преобразование для кадра субъекта в виде преобразования Live Link, либо идентификатор, если преобразования отсутствуют.

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetRootTransform ``

## `` LiveLinkBlueprintLibrary:GetSourceMachineName ``

Получает название автомата источника LiveLink через его дескриптор

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetSourceMachineName ``

## `` LiveLinkBlueprintLibrary:GetSourceStatus ``

Получает статус текста источника LiveLink через его дескриптор

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetSourceStatus ``

## `` LiveLinkBlueprintLibrary:GetSourceType ``

Получить тип источника Live Link через его дескриптор

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetSourceType ``

## `` LiveLinkBlueprintLibrary:GetSourceTypeFromGuid ``

Получить тип источника от указанного ГУИД
@param SourceGuid ГУИД, идентифицирующий источник Live Link
@return Возвращает тип источника в текстовом виде

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetSourceTypeFromGuid ``

## `` LiveLinkBlueprintLibrary:GetSpecificLiveLinkSubjectRole ``

Получить роль субъекта из определённого источника

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetSpecificLiveLinkSubjectRole ``

## `` LiveLinkBlueprintLibrary:GetTransformByIndex ``

Возвращает преобразование Live Link, сохранённую в кадре субъекта с указанным индексом. Возвращает преобразование идентификатора, если индекс преобразования недопустимый.

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetTransformByIndex ``

## `` LiveLinkBlueprintLibrary:GetTransformByName ``

Возвращает трансформацию LiveLink, сохранённую в кадре субъекта с заданным названием. Возвращает трансформацию идентификации, если название трансформации недействительно.

`` /Script/LiveLink.LiveLinkBlueprintLibrary:GetTransformByName ``

## `` LiveLinkBlueprintLibrary:HasParent ``

Возвращает информацию о наличии родительской трансформации у трансформации LiveLink

`` /Script/LiveLink.LiveLinkBlueprintLibrary:HasParent ``

## `` LiveLinkBlueprintLibrary:IsLiveLinkSubjectEnabled ``

Имеет или нет клиент включённый субъект с указанным именем.
Может быть включён только один субъект с определенным именем.
В начале кадра делается снимок состояния включённых субъектов.
Этот снимок состояния определяет, какой субъект будет использоваться на протяжении данного кадра.

`` /Script/LiveLink.LiveLinkBlueprintLibrary:IsLiveLinkSubjectEnabled ``

## `` LiveLinkBlueprintLibrary:IsSourceStillValid ``

Проверяет допустимость источника LiveLink на основе его дескриптора

`` /Script/LiveLink.LiveLinkBlueprintLibrary:IsSourceStillValid ``

## `` LiveLinkBlueprintLibrary:IsSpecificLiveLinkSubjectEnabled ``

Показывает, является ли субъект из указанного источника включённым.
Может быть включён только один субъект с определённым именем.
В начале кадра делается снимок состояния включённых субъектов.
Этот снимок состояния определяет, какой субъект будет использоваться на протяжении данного кадра.

`` /Script/LiveLink.LiveLinkBlueprintLibrary:IsSpecificLiveLinkSubjectEnabled ``

## `` LiveLinkBlueprintLibrary:NumberOfTransforms ``

Возвращает количество преобразований, хранящихся в кадре субъекта

`` /Script/LiveLink.LiveLinkBlueprintLibrary:NumberOfTransforms ``

## `` LiveLinkBlueprintLibrary:ParentBoneSpaceTransform ``

Возвращает значение преобразования в родительском пространстве для указанного преобразования LiveLink

`` /Script/LiveLink.LiveLinkBlueprintLibrary:ParentBoneSpaceTransform ``

## `` LiveLinkBlueprintLibrary:PauseSubject ``

Приостановка субъекта и остановка его расчёта на последних данных, полученных им.

`` /Script/LiveLink.LiveLinkBlueprintLibrary:PauseSubject ``

## `` LiveLinkBlueprintLibrary:RemoveSource ``

Запрашивает завершение работы заданного источника LiveLink по его дескриптору

`` /Script/LiveLink.LiveLinkBlueprintLibrary:RemoveSource ``

## `` LiveLinkBlueprintLibrary:SetLiveLinkSubjectEnabled ``

Включает субъект из указанного источника, отключая другие субъекты в процессе.
Может быть включён только один субъект с определённым именем.
В начале кадра делается снимок состояния включённых субъектов.
Этот снимок состояния определяет, какой субъект будет использоваться на протяжении данного кадра.
SetSubjectEnabled применяется в следующем кадре.

`` /Script/LiveLink.LiveLinkBlueprintLibrary:SetLiveLinkSubjectEnabled ``

## `` LiveLinkBlueprintLibrary:TransformName ``

Возвращает название указанного преобразования LiveLink

`` /Script/LiveLink.LiveLinkBlueprintLibrary:TransformName ``

## `` LiveLinkBlueprintLibrary:TransformNames ``

Возвращает массив названий преобразований, хранящихся в кадре субъекта

`` /Script/LiveLink.LiveLinkBlueprintLibrary:TransformNames ``

## `` LiveLinkBlueprintLibrary:UnpauseSubject ``

Отменить паузу субъекта, возобновив его нормальную работу.

`` /Script/LiveLink.LiveLinkBlueprintLibrary:UnpauseSubject ``

## `` LiveLinkDataPreview:InitializeSubjects ``

Инициализировать все субъекты.

`` /Script/LiveLink.LiveLinkDataPreview:InitializeSubjects ``

## `` LiveLinkDataPreview:SetEnableLiveLinkData ``

Остановить или запустить расчёт анимации.
@param bNewEvaluate Включить расчёт данных Live Link

`` /Script/LiveLink.LiveLinkDataPreview:SetEnableLiveLinkData ``

## `` LiveLinkDataPreviewComponent:SetDrawLabels ``

Показать или скрыть метки
@param bNewDrawLabel Новая видимость меток..
//TODO: ещё не реализовано, ожидается режим немедленной отрисовки монтажного кадра

`` /Script/LiveLink.LiveLinkDataPreviewComponent:SetDrawLabels ``

## `` LiveLinkDataPreviewComponent:SetEvaluateLiveLinkData ``

Остановить или запустить обновления анимации.
@param bNewEvaluateLiveLink Новое состояние расчёта.

`` /Script/LiveLink.LiveLinkDataPreviewComponent:SetEvaluateLiveLinkData ``

## `` LiveLinkMessageBusFinder:ConnectToProvider ``

Подключается к указанному источнику шины сообщений и возвращает дескриптор созданному источнику LiveLink

@param Provider Источник для подключения.
@param SourceHandle Дескриптор для созданного источника LiveLink, позволяющий запрашивать информацию о созданном источнике, а также запрашивать завершение работы

`` /Script/LiveLink.LiveLinkMessageBusFinder:ConnectToProvider ``

## `` LiveLinkMessageBusFinder:ConstructMessageBusFinder ``

Создаёт новый инструмент поиска шины сообщений, позволяющий обнаруживать доступные источники шины сообщений в сети

@return Новый созданный инструмент поиска шины сообщений

`` /Script/LiveLink.LiveLinkMessageBusFinder:ConstructMessageBusFinder ``

## `` LiveLinkMessageBusFinder:GetAvailableProviders ``

Транслирует сообщение в сеть и возвращает список всех источников, ответивших до истечения заданного времени.

@param AvailableProviders Будет содержать коллекцию найденных источников шины сообщений.
@param Duration Длительность ожидания ответов (в секундах)

`` /Script/LiveLink.LiveLinkMessageBusFinder:GetAvailableProviders ``

## `` LiveLinkPreset:AddToClient ``

Добавить источники и субъекты из этой готовой настройки, но оставить уже существующие связанные источники и субъекты.

@param bRecreatePresets      Если true и объекты и источники из этой заготовки уже существуют, мы создадим их заново.

@return true, если все источники и субъекты из этой заготовки могут быть созданы и добавлены.

`` /Script/LiveLink.LiveLinkPreset:AddToClient ``

## `` LiveLinkPreset:ApplyToClientLatent ``

Удалить все использовавшиеся ранее источники и субъекты и добавить источники и субъекты из этой заготовки.
@return Возвращает "true" если все источники и субъекты из этой заготовки могут быть созданы и добавлены.

`` /Script/LiveLink.LiveLinkPreset:ApplyToClientLatent ``

## `` LiveLinkPreset:BuildFromClient ``

Сбросить эту заготовку и построить список источников и субъектов из клиента.

`` /Script/LiveLink.LiveLinkPreset:BuildFromClient ``

