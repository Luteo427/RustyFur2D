# PixelStreaming2

[Все модули](README.md)

## `` PixelStreaming2AudioComponent:IsListeningToPlayer ``

True, если прослушивается подключённый одноранговый узел WebRTC через потоковую передачу пикселей.

`` /Script/PixelStreaming2.PixelStreaming2AudioComponent:IsListeningToPlayer ``

## `` PixelStreaming2AudioComponent:ListenTo ``

Прослушивать определённый проигрыватель в модуле загрузки по умолчанию. Если проигрыватель не найден, этот компонент не будет воспроизводить звук.

`` /Script/PixelStreaming2.PixelStreaming2AudioComponent:ListenTo ``

## `` PixelStreaming2AudioComponent:Reset ``

Останавливает прослушивание любого подключённого проигрывателя/узла и сбрасывает внутреннее состояние, чтобы компонент снова был готов к прослушиванию.

`` /Script/PixelStreaming2.PixelStreaming2AudioComponent:Reset ``

## `` PixelStreaming2AudioComponent:StreamerListenTo ``

Прослушивание определённого проигрывателя. Если проигрыватель не найден, этот компонент не будет воспроизводить звук.

`` /Script/PixelStreaming2.PixelStreaming2AudioComponent:StreamerListenTo ``

## `` PixelStreaming2Blueprints:AddJsonStringValue ``

Вспомогательная функция для добавления строкового поля в дескриптор JSON. Создаёт
новый дескриптор, который затем может быть связан для добавления дополнительных строковых полей.
@param Descriptor — Начальный дескриптор JSON, который может быть изначально пуст.
@param FieldName — Название поля для добавления в JSON.
@param StringValue — Значение строки, связанное с названием поля.
@param NewDescriptor — Дескриптор JSON с добавленным строковым полем.
@param Success — Принимает значение true, если строковое поле может быть успешно добавлено.

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:AddJsonStringValue ``

## `` PixelStreaming2Blueprints:ForceKeyFrame ``

Отправлять опорный кадр на модуль трансляции по умолчанию (если задан).

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:ForceKeyFrame ``

## `` PixelStreaming2Blueprints:FreezeFrame ``

Сделать стоп-кадр видеопоток заданного по умолчанию модуля трансляции (если есть).
@param   Texture         Отображаемый стоп-кадр. Если null, показать последний транслированный кадр.

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:FreezeFrame ``

## `` PixelStreaming2Blueprints:GetConnectedPlayers ``

@brief Получить подключённых игроков

@return TArray<FString> Подключённые игроки

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:GetConnectedPlayers ``

## `` PixelStreaming2Blueprints:GetDefaultStreamerID ``

Получить идентификатор модуля загрузки по умолчанию

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:GetDefaultStreamerID ``

## `` PixelStreaming2Blueprints:GetDelegates ``

Получить одиночный элемент. Это позволяет привязывать схемы определённых приложений
к интересующим делегатам.

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:GetDelegates ``

## `` PixelStreaming2Blueprints:GetJsonStringValue ``

Вспомогательная функция для извлечения строкового поля из дескриптора JSON
взаимодействия интерфейса по названию его поля.
Название поля может быть иерархическим, разделённым точкой. Например,
чтобы обратиться к значению ширины приведённой выше команды разрешения, следует ввести
"Resolution.Width", чтобы получить значение ширины.
@param Descriptor — Дескриптор JSON взаимодействия интерфейса.
@param FieldName — Название поля для поиска в JSON.
@param StringValue — Значение строки, связанное с названием поля.
@param Success — Принимает значение true, если поле существует в данных JSON.

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:GetJsonStringValue ``

## `` PixelStreaming2Blueprints:KickPlayer ``

Удалить проигрыватель, подключённый к модулю трансляции по умолчанию (если есть модуль трансляции по умолчанию).
@param   PlayerId         Идентификатор удаляемого проигрывателя.

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:KickPlayer ``

## `` PixelStreaming2Blueprints:SendFile ``

Отправляет указанный файл через канал данных подключения партнёра WebRTC. Расширение и тип MIME используются для восстановления файла на фронтенде

@param   FilePath        Путь к файлу, который будет отправлен
@param   MimeType        Тип MIME файла. Используется для восстановления файлов на фронтенде
@param   FileExtension   Расширение файла. Используется для восстановления файла на фронтенде

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:SendFile ``

## `` PixelStreaming2Blueprints:SendFileAsByteArray ``

Отправляет указанный массив байтов через канал данных подключения партнёра WebRTC. Расширение и тип MIME используются для восстановления файла на фронтенде

@param   ByteArray       Необработанные данные, которые будут отправлены по каналу передачи данных
@param   MimeType        Тип MIME файла. Используется для восстановления на переднем конце
@param   FileExtension   Расширение файла. Используется для восстановления файла на фронтенде

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:SendFileAsByteArray ``

## `` PixelStreaming2Blueprints:StreamerForceKeyFrame ``

Отправить опорный кадр в указанный модуль трансляции.

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:StreamerForceKeyFrame ``

## `` PixelStreaming2Blueprints:StreamerFreezeStream ``

Сделать стоп-кадр видеопотока указанного модуля трансляции видео.
@param       StreamerId              Идентификатор модуля трансляции, для которого делается стоп-кадр.
@param   Texture         Отображаемый стоп-кадр. Если null, показать последний транслированный кадр.

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:StreamerFreezeStream ``

## `` PixelStreaming2Blueprints:StreamerGetConnectedPlayers ``

@brief Получить подключённых игроков

@param StreamerId    Модуль загрузки, список игроков которого нужно получить
@return TArray<FString> Подключённые игроки

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:StreamerGetConnectedPlayers ``

## `` PixelStreaming2Blueprints:StreamerKickPlayer ``

Удалить проигрыватель, подключённый к указанному модулю трансляции.
@param       StreamerId              Модуль трансляции, к которому принадлежит проигрыватель
@param   PlayerId        Идентификатор удаляемого проигрывателя.

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:StreamerKickPlayer ``

## `` PixelStreaming2Blueprints:StreamerSendFile ``

Отправляет указанный файл через канал данных подключения партнёра WebRTC. Расширение и тип MIME используются для восстановления файла на фронтенде

@param       StreamerId              Использование модуля загрузки при отправке данных
@param   FilePath        Путь к файлу, который будет отправлен
@param   MimeType        Тип MIME файла. Используется для восстановления файлов на фронтенде
@param   FileExtension   Расширение файла. Используется для восстановления файла на фронтенде

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:StreamerSendFile ``

## `` PixelStreaming2Blueprints:StreamerSendFileAsByteArray ``

Отправляет указанный массив байтов через канал данных подключения партнёра WebRTC. Расширение и тип MIME используются для восстановления файла на фронтенде

@param       StreamerId              Использование модуля загрузки при отправке данных
@param   ByteArray       Необработанные данные, которые будут отправлены по каналу передачи данных
@param   MimeType        Тип MIME файла. Используется для восстановления на переднем конце
@param   FileExtension   Расширение файла. Используется для восстановления файла на фронтенде

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:StreamerSendFileAsByteArray ``

## `` PixelStreaming2Blueprints:StreamerUnfreezeStream ``

Возобновить видеопоток указанного модуля трансляции.
@param StreamerId            Идентификатор модуля трансляции, которую нужно возобновить.

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:StreamerUnfreezeStream ``

## `` PixelStreaming2Blueprints:UnfreezeFrame ``

Возобновить видеопоток модуля трансляции по умолчанию (если имеется).

`` /Script/PixelStreaming2.PixelStreaming2Blueprints:UnfreezeFrame ``

## `` PixelStreaming2Input:AddJsonStringValue ``

Вспомогательная функция для добавления строкового поля в дескриптор JSON. Создаёт
новый дескриптор, который затем может быть связан для добавления дополнительных строковых полей.
@param Descriptor — Начальный дескриптор JSON, который может быть изначально пуст.
@param FieldName — Название поля для добавления в JSON.
@param StringValue — Значение строки, связанное с названием поля.
@param NewDescriptor — Дескриптор JSON с добавленным строковым полем.
@param Success — Принимает значение true, если строковое поле может быть успешно добавлено.

`` /Script/PixelStreaming2.PixelStreaming2Input:AddJsonStringValue ``

## `` PixelStreaming2Input:GetJsonStringValue ``

Вспомогательная функция для извлечения строкового поля из дескриптора JSON
взаимодействия интерфейса по названию его поля.
Название поля может быть иерархическим, разделённым точкой. Например,
чтобы обратиться к значению ширины приведённой выше команды разрешения, следует ввести
"Разрешение.Ширина", чтобы получить значение ширины.
@param Descriptor — Дескриптор JSON взаимодействия интерфейса.
@param FieldName — Название поля для поиска в JSON.
@param StringValue — Значение строки, связанное с названием поля.
@param Success — Принимает значение true, если поле существует в данных JSON.

`` /Script/PixelStreaming2.PixelStreaming2Input:GetJsonStringValue ``

## `` PixelStreaming2Input:SendPixelStreaming2Response ``

Отправить ответ обратно источнику взаимодействий с интерфейсом.
@param Descriptor — Строка типового дескриптора.

`` /Script/PixelStreaming2.PixelStreaming2Input:SendPixelStreaming2Response ``

## `` PixelStreaming2VideoComponent:IsWatchingPlayer ``

True, если подключённый узел WebRTC просматривается через Pixel Streaming.

`` /Script/PixelStreaming2.PixelStreaming2VideoComponent:IsWatchingPlayer ``

## `` PixelStreaming2VideoComponent:Reset ``

Останавливает просмотр любого подключённого проигрывателя/узла и сбрасывает внутреннее состояние, чтобы компонент снова был готов к просмотру.

`` /Script/PixelStreaming2.PixelStreaming2VideoComponent:Reset ``

## `` PixelStreaming2VideoComponent:StreamerWatch ``

Просмотр определённого проигрывателя. Если проигрыватель не найден, этот компонент не будет воспроизводить видео.

`` /Script/PixelStreaming2.PixelStreaming2VideoComponent:StreamerWatch ``

## `` PixelStreaming2VideoComponent:Watch ``

Просматривать определённый проигрыватель в модуле трансляции по умолчанию. Если проигрыватель не найден, этот компонент не будет воспроизводить видео.

`` /Script/PixelStreaming2.PixelStreaming2VideoComponent:Watch ``

