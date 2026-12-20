# MediaStream

[Все модули](README.md)

## `` MediaStream:EnsurePlayer ``

Создаёт проигрыватель, если он ещё не существует.
@param  bInForceRecreatePlayer Удаляет и заново создаёт проигрыватель.
@return True, если допустимый проигрыватель существует.

`` /Script/MediaStream.MediaStream:EnsurePlayer ``

## `` MediaStream:GetPlayer ``

@return Получает активный проигрыватель медиапотока.

`` /Script/MediaStream.MediaStream:GetPlayer ``

## `` MediaStream:GetSource ``

@return Возвращает текущий источник медиапотока. Может быть недействителен.

`` /Script/MediaStream.MediaStream:GetSource ``

## `` MediaStream:HasValidSource ``

@return Возвращает true, если схема источника медиа не пуста. Это не гарантирует корректность источника, только его допустимость.

`` /Script/MediaStream.MediaStream:HasValidSource ``

## `` MediaStream:ResolveSource ``

@return Источник в конце цепочки игроков прокси-сервера, либо локальный, если сервер локальный. Если
цепочка прерывается, будет возвращена последняя ссылка в источнике цепочки.

`` /Script/MediaStream.MediaStream:ResolveSource ``

## `` MediaStream:SetSource ``

Задаёт новый источник потока мультимедиа и инициализирует проигрыватель. Он должен быть готов к использованию, если функция возвращает true.
@param InSource Новый источник.
@return True, если источник успешно применён.

`` /Script/MediaStream.MediaStream:SetSource ``

## `` MediaStreamLocalPlayer:OnMediaOpened ``

Вызывается при запуске медиа игрока.

`` /Script/MediaStream.MediaStreamLocalPlayer:OnMediaOpened ``

## `` MediaStreamObjectHandlerSubsystem:CanHandleObject ``

Проверяет, имеет или нет указанный класс обработчик класса. Также проверяет каждый суперкласс.
@param InClass Проверяемый класс.
@return True, если любой обработчик может обрабатывать этот класс.

`` /Script/MediaStream.MediaStreamObjectHandlerSubsystem:CanHandleObject ``

## `` MediaStreamObjectHandlerSubsystem:CreateMediaPlayer ``

Создать или обновить UMediaPlayer для указанного источника.
Примечание: обычно это означает загрузку источника медиаресурса. @see bCanLoadSource.
@return Проигрыватель или nullptr.

`` /Script/MediaStream.MediaStreamObjectHandlerSubsystem:CreateMediaPlayer ``

## `` MediaStreamObjectHandlerSubsystem:Get ``

@return Возвращает экземпляр этой подсистемы.

`` /Script/MediaStream.MediaStreamObjectHandlerSubsystem:Get ``

## `` MediaStreamObjectHandlerSubsystem:HasObjectHandler ``

Проверяет, зарегистрирован или нет обработчик для класса.
@param InClass Проверяемый класс. Требуется точное совпадение.
@return Возвращает true, если обработчик зарегистрирован.

`` /Script/MediaStream.MediaStreamObjectHandlerSubsystem:HasObjectHandler ``

## `` MediaStreamPlayer:ApplyPlayerConfig ``

Применяет текущую конфигурацию проигрывателя к текущему медиапроигрывателю.
Обычно это происходит автоматически.

`` /Script/MediaStream.MediaStreamPlayer:ApplyPlayerConfig ``

## `` MediaStreamPlayer:ApplyTextureConfig ``

Применяет текущую конфигурацию текстуры к текущей текстуре медиа.
Обычно это происходит автоматически.

`` /Script/MediaStream.MediaStreamPlayer:ApplyTextureConfig ``

## `` MediaStreamPlayer:Close ``

Закрывает текущий медиапроигрыватель.
@return True в случае успеха.

`` /Script/MediaStream.MediaStreamPlayer:Close ``

## `` MediaStreamPlayer:FastForward ``

Перематывает текущее медиа до конца.
@return True в случае успеха.

`` /Script/MediaStream.MediaStreamPlayer:FastForward ``

## `` MediaStreamPlayer:GetMediaTexture ``

@return Получает подобъект текстуры медиа.

`` /Script/MediaStream.MediaStreamPlayer:GetMediaTexture ``

## `` MediaStreamPlayer:GetPlaybackState ``

@return Получает состояние воспроизведения медиапроигрывателя.

`` /Script/MediaStream.MediaStreamPlayer:GetPlaybackState ``

## `` MediaStreamPlayer:GetPlayer ``

@returns Возвращает активный проигрыватель, если он существует и является допустимым.

`` /Script/MediaStream.MediaStreamPlayer:GetPlayer ``

## `` MediaStreamPlayer:GetPlayerConfig ``

@return Возвращает конфигурацию текущего проигрывателя.

`` /Script/MediaStream.MediaStreamPlayer:GetPlayerConfig ``

## `` MediaStreamPlayer:GetPlaylistIndex ``

@return Возвращает индекс активного плейлиста. Может не соответствовать фактическому проигрывателю. В случае ошибки возвращает –1.

`` /Script/MediaStream.MediaStreamPlayer:GetPlaylistIndex ``

## `` MediaStreamPlayer:GetPlaylistNum ``

@return Возвращает размер текущего плейлиста. В случае ошибки возвращает –1.

`` /Script/MediaStream.MediaStreamPlayer:GetPlaylistNum ``

## `` MediaStreamPlayer:GetRequestedSeekFrame ``

@return Смещение кадра в запрошенном медиафайле.

`` /Script/MediaStream.MediaStreamPlayer:GetRequestedSeekFrame ``

## `` MediaStreamPlayer:GetRequestedSeekTime ``

@return Смещение времени в запрошенном медиафайле.

`` /Script/MediaStream.MediaStreamPlayer:GetRequestedSeekTime ``

## `` MediaStreamPlayer:GetSourceStream ``

@return Для прокси-потоков возвращает поток, из которого поступают данные.

`` /Script/MediaStream.MediaStreamPlayer:GetSourceStream ``

## `` MediaStreamPlayer:GetTextureConfig ``

@return Возвращает текущую конфигурацию текстуры.

`` /Script/MediaStream.MediaStreamPlayer:GetTextureConfig ``

## `` MediaStreamPlayer:HasValidPlayer ``

@return Возвращает true, если есть активный и действительный проигрыватель.

`` /Script/MediaStream.MediaStreamPlayer:HasValidPlayer ``

## `` MediaStreamPlayer:IsReadOnly ``

Возвращает информацию о том, могут или нет элементы управления этого проигрывателя выполнять какие-либо действия.

`` /Script/MediaStream.MediaStreamPlayer:IsReadOnly ``

## `` MediaStreamPlayer:Next ``

Переход к следующему элементу в плейлисте. Возможен только с источниками плейлиста.
@return True в случае успеха.

`` /Script/MediaStream.MediaStreamPlayer:Next ``

## `` MediaStreamPlayer:OpenSource ``

Открывает источник, если он ещё не открыт.
@return True в случае успеха.

`` /Script/MediaStream.MediaStreamPlayer:OpenSource ``

## `` MediaStreamPlayer:Pause ``

Приостанавливает текущее воспроизведение медиа.
@return True в случае успеха.

`` /Script/MediaStream.MediaStreamPlayer:Pause ``

## `` MediaStreamPlayer:Play ``

Продолжение воспроизведения текущего медиа.
@return True в случае успеха.

`` /Script/MediaStream.MediaStreamPlayer:Play ``

## `` MediaStreamPlayer:Previous ``

Переход к предыдущему элементу плейлиста. Возможен только с источниками плейлиста.
@return True в случае успеха.

`` /Script/MediaStream.MediaStreamPlayer:Previous ``

## `` MediaStreamPlayer:Rewind ``

Ищет начало текущего медиа.
@return True в случае успеха.

`` /Script/MediaStream.MediaStreamPlayer:Rewind ``

## `` MediaStreamPlayer:SetPlaybackState ``

Задаёт состояние воспроизведения медиапроигрывателя.
@param InState Целевое состояние изменения.
@return Возвращает true при успешном выполнении. False при неудаче или недопустимом состоянии проигрывателя.

`` /Script/MediaStream.MediaStreamPlayer:SetPlaybackState ``

## `` MediaStreamPlayer:SetPlayerConfig ``

Обновить конфигурацию текущего проигрывателя (и любого нового проигрывателя).
@param InPlayerConfig Новая конфигурация.

`` /Script/MediaStream.MediaStreamPlayer:SetPlayerConfig ``

## `` MediaStreamPlayer:SetPlaylistIndex ``

Метод установки событий.
@param InIndex Индекс начала воспроизведения.
@return Возвращает true при успешном выполнении. False при неудаче или недопустимом состоянии проигрывателя.

`` /Script/MediaStream.MediaStreamPlayer:SetPlaylistIndex ``

## `` MediaStreamPlayer:SetRequestedSeekFrame ``

Задаёт кадр в работающем в данный момент проигрывателе (если возможно).
@param InFrame Смещение кадра в запрошенном медиафайле.
@return Возвращает true при успешном выполнении. False при неудаче или недопустимом состоянии проигрывателя.

`` /Script/MediaStream.MediaStreamPlayer:SetRequestedSeekFrame ``

## `` MediaStreamPlayer:SetRequestedSeekTime ``

Задаёт время в работающем в данный момент проигрывателе (если возможно).
@param InTime Смещение времени в запрошенном медиаресурсе.
@return Возвращает true при успешном выполнении. False при неудаче или недопустимом состоянии проигрывателя.

`` /Script/MediaStream.MediaStreamPlayer:SetRequestedSeekTime ``

## `` MediaStreamPlayer:SetTextureConfig ``

Обновить конфигурацию текущей текстуры (и любой новой текстуры).
@param InTextureConfig Новая конфигурация.

`` /Script/MediaStream.MediaStreamPlayer:SetTextureConfig ``

## `` MediaStreamSchemeHandlerSubsystem:CreateOrUpdatePlayer ``

Создать или обновить UMediaPlayer для указанного источника.
Примечание: обычно это означает загрузку источника медиаресурса. @see bCanLoadSource.
@return Проигрыватель или nullptr.

`` /Script/MediaStream.MediaStreamSchemeHandlerSubsystem:CreateOrUpdatePlayer ``

## `` MediaStreamSchemeHandlerSubsystem:CreateSource ``

Создать источник медиапотока из схемы и пути. Должен иметь зарегистрированный обработчик.
@param InOuter Контейнер источника.
@param InScheme Схема, используемая для разрешения пути.
@param InPath Путь к медиаисточнику. Не должен быть закодирован в Url.
@return Действительный объект источника потока или none при недопустимом URL.

`` /Script/MediaStream.MediaStreamSchemeHandlerSubsystem:CreateSource ``

## `` MediaStreamSchemeHandlerSubsystem:Get ``

@return Возвращает экземпляр этой подсистемы.

`` /Script/MediaStream.MediaStreamSchemeHandlerSubsystem:Get ``

## `` MediaStreamSchemeHandlerSubsystem:GetSchemeHandlerNames ``

@return Получает список зарегистрированных обработчиков схем.

`` /Script/MediaStream.MediaStreamSchemeHandlerSubsystem:GetSchemeHandlerNames ``

## `` MediaStreamSchemeHandlerSubsystem:HasSchemeHandler ``

Проверяет, зарегистрирован или нет обработчик схемы.
@param InScheme Проверяемая схема.
@return Возвращает true, если обработчик зарегистрирован.

`` /Script/MediaStream.MediaStreamSchemeHandlerSubsystem:HasSchemeHandler ``

## `` MediaStreamSourceBlueprintLibrary:IsAssetPathValid ``

Проверяет путь к ресурсу и определяет, является ли он допустимым для источника медиапотока.
@param InPath Путь к ресурсу, который необходимо проверить.
@return Возвращает значение true, если ресурс допустим.

`` /Script/MediaStream.MediaStreamSourceBlueprintLibrary:IsAssetPathValid ``

## `` MediaStreamSourceBlueprintLibrary:IsAssetSoftPathValid ``

Проверяет мягкий путь к ресурсу и определяет, является ли он допустимым для источника медиапотока.
@param InPath Мягкий путь к ресурсу, который необходимо проверить.
@return Возвращает значение true, если ресурс допустим.

`` /Script/MediaStream.MediaStreamSourceBlueprintLibrary:IsAssetSoftPathValid ``

## `` MediaStreamSourceBlueprintLibrary:IsAssetValid ``

Проверяет указатель на ресурс и определяет, является ли он допустимым для источника медиапотока.
@param InAsset Ресурс, который необходимо проверить.
@return Возвращает значение true, если ресурс допустим.

`` /Script/MediaStream.MediaStreamSourceBlueprintLibrary:IsAssetValid ``

## `` MediaStreamSourceBlueprintLibrary:IsValidMediaSource ``

Проверяет, не установлен ли тип источника медиапотока в значение "Нет", и соответствует ли он допустимому значению.
Также проверяет, указан ли путь.
@param InSource Источник, который нужно проверить.
@return Возвращает значение true, если источник допустим. Это не гарантирует корректность источника, только его допустимость.

`` /Script/MediaStream.MediaStreamSourceBlueprintLibrary:IsValidMediaSource ``

## `` MediaStreamSourceBlueprintLibrary:MakeMediaSourceFromAsset ``

Создать источник медиапотока из ресурса. Должен иметь зарегистрированный обработчик.
@param InMediaStream Медиапоток, которому принадлежит источник
@param InObject Объект для воспроизведения.
@return Возвращает допустимый объект источника потока или "Нет", если объект недопустим.

`` /Script/MediaStream.MediaStreamSourceBlueprintLibrary:MakeMediaSourceFromAsset ``

## `` MediaStreamSourceBlueprintLibrary:MakeMediaSourceFromFile ``

Создать источник медиапотока из имени файла.
@param InMediaStream Медиапоток, которому принадлежит источник
@param InFileName Путь к имени файла. Должен быть указан полный путь или относительный путь к корню проекта или движка.
@return Возвращает допустимый объект источника потока или "Нет", если файл не найден.

`` /Script/MediaStream.MediaStreamSourceBlueprintLibrary:MakeMediaSourceFromFile ``

## `` MediaStreamSourceBlueprintLibrary:MakeMediaSourceFromSchemePath ``

Создать источник медиапотока из ресурса. Должен иметь зарегистрированный обработчик.
@param InMediaStream Медиапоток, которому принадлежит источник
@param InScheme Схема источника.
@param InPath Путь к источнику.
@return Возвращает допустимый объект источника потока или "Нет", если объект недопустим.

`` /Script/MediaStream.MediaStreamSourceBlueprintLibrary:MakeMediaSourceFromSchemePath ``

## `` MediaStreamSourceBlueprintLibrary:MakeMediaSourceFromStreamName ``

Создать источник медиапотока из названия потока. Необходимо задать через диспетчер источников медиа.
@param InMediaStream Медиапоток, которому принадлежит источник
@param InScheme Название зарегистрированного потока.
@return Возвращает допустимый объект источника потока или "Нет", если поток недопустим или не найден.

`` /Script/MediaStream.MediaStreamSourceBlueprintLibrary:MakeMediaSourceFromStreamName ``

## `` MediaStreamSourceBlueprintLibrary:MakeMediaSourceFromSubobject ``

Создать источник медиапотока из объекта.
@param InMediaStream Медиапоток, которому принадлежит источник
@param InRootObject Корень относительного пути.
@param InObject Объект для воспроизведения. Должен иметь общего предка с медиапотоком, но это не обязательно.
@return Возвращает допустимый объект источника потока или "Нет", если файл не найден.

`` /Script/MediaStream.MediaStreamSourceBlueprintLibrary:MakeMediaSourceFromSubobject ``

## `` MediaStreamSourceBlueprintLibrary:MakeMediaSourceFromSubobjectClass ``

Создать источник медиапотока путём создания экземпляра заданного класса.
@param InMediaStream Медиапоток, которому принадлежит источник
@param InClass Класс воспроизводимого объекта.
@param InOuter Внешний объект создаваемого объекта. По умолчанию используется объект медиапотока.
@return Возвращает допустимый объект источника потока или "Нет", если файл не найден.

`` /Script/MediaStream.MediaStreamSourceBlueprintLibrary:MakeMediaSourceFromSubobjectClass ``

