# PixelStreaming

[Все модули](README.md)

## `` PixelStreamingAudioComponent:IsListeningToPlayer ``

True, если прослушивается подключённый одноранговый узел WebRTC через потоковую передачу пикселей.

`` /Script/PixelStreaming.PixelStreamingAudioComponent:IsListeningToPlayer ``

## `` PixelStreamingAudioComponent:ListenTo ``

Прослушивать определённый проигрыватель в модуле загрузки по умолчанию. Если проигрыватель не найден, этот компонент не будет воспроизводить звук.

`` /Script/PixelStreaming.PixelStreamingAudioComponent:ListenTo ``

## `` PixelStreamingAudioComponent:Reset ``

Останавливает прослушивание любого подключённого проигрывателя/узла и сбрасывает внутреннее состояние, чтобы компонент снова был готов к прослушиванию.

`` /Script/PixelStreaming.PixelStreamingAudioComponent:Reset ``

## `` PixelStreamingAudioComponent:StreamerListenTo ``

Прослушивание определённого проигрывателя. Если проигрыватель не найден, этот компонент не будет воспроизводить звук.

`` /Script/PixelStreaming.PixelStreamingAudioComponent:StreamerListenTo ``

## `` PixelStreamingBlueprints:ForceKeyFrame ``

Отправить опорный кадр.

`` /Script/PixelStreaming.PixelStreamingBlueprints:ForceKeyFrame ``

## `` PixelStreamingBlueprints:FreezeFrame ``

Заморозить потоковую передачу пикселей.
@param   Texture         Отображаемый стоп-кадр. При значении null производится захват фонового буфера.

`` /Script/PixelStreaming.PixelStreamingBlueprints:FreezeFrame ``

## `` PixelStreamingBlueprints:GetConnectedPlayers ``

@brief Получить подключённых игроков

@return TArray<FString> Подключённые игроки

`` /Script/PixelStreaming.PixelStreamingBlueprints:GetConnectedPlayers ``

## `` PixelStreamingBlueprints:GetDefaultStreamerID ``

Получить идентификатор модуля загрузки по умолчанию

`` /Script/PixelStreaming.PixelStreamingBlueprints:GetDefaultStreamerID ``

## `` PixelStreamingBlueprints:GetPixelStreamingDelegates ``

Получить одиночный элемент. Это позволяет привязывать схемы определённых приложений
к интересующим делегатам.

`` /Script/PixelStreaming.PixelStreamingBlueprints:GetPixelStreamingDelegates ``

## `` PixelStreamingBlueprints:KickPlayer ``

Удалить игрока
@param   PlayerId         Идентификатор удаляемого игрока.

`` /Script/PixelStreaming.PixelStreamingBlueprints:KickPlayer ``

## `` PixelStreamingBlueprints:SendFile ``

Отправляет указанный файл через канал данных подключения партнёра WebRTC. Расширение и тип MIME используются для восстановления файла на фронтенде

@param   FilePath        Путь к файлу, который будет отправлен
@param   MimeType        Тип MIME файла. Используется для восстановления файлов на фронтенде
@param   FileExtension   Расширение файла. Используется для восстановления файла на фронтенде

`` /Script/PixelStreaming.PixelStreamingBlueprints:SendFile ``

## `` PixelStreamingBlueprints:SendFileAsByteArray ``

Отправляет указанный массив байтов через канал данных подключения партнёра WebRTC. Расширение и тип MIME используются для восстановления файла на фронтенде

@param   ByteArray       Необработанные данные, которые будут отправлены по каналу передачи данных
@param   MimeType        Тип MIME файла. Используется для восстановления на переднем конце
@param   FileExtension   Расширение файла. Используется для восстановления файла на фронтенде

`` /Script/PixelStreaming.PixelStreamingBlueprints:SendFileAsByteArray ``

## `` PixelStreamingBlueprints:SetPlayerLayerPreference ``

Установить предпочтение слоя для конкретного игрока
@param PlayerId                      Идентификатор игрока, для которого устанавливается предпочтение слоя.
@param SpatialLayerId        Идентификатор пространственного слоя
@param TemporalLayerId       Идентификатор временного слоя

`` /Script/PixelStreaming.PixelStreamingBlueprints:SetPlayerLayerPreference ``

## `` PixelStreamingBlueprints:StreamerFreezeStream ``

Заморозить потоковую передачу пикселей.
@param       StreamerId              Идентификатор замораживаемого модуля загрузки.
@param   Texture         Отображаемый стоп-кадр. При значении null производится захват фонового буфера.

`` /Script/PixelStreaming.PixelStreamingBlueprints:StreamerFreezeStream ``

## `` PixelStreamingBlueprints:StreamerGetConnectedPlayers ``

@brief Получить подключённых игроков

@param StreamerId    Модуль загрузки, список игроков которого нужно получить
@return TArray<FString> Подключённые игроки

`` /Script/PixelStreaming.PixelStreamingBlueprints:StreamerGetConnectedPlayers ``

## `` PixelStreamingBlueprints:StreamerKickPlayer ``

Удалить игрока.
@param       StreamerId              Модуль загрузки, к которому принадлежит игрок
@param   PlayerId        ID удаляемого игрока.

`` /Script/PixelStreaming.PixelStreamingBlueprints:StreamerKickPlayer ``

## `` PixelStreamingBlueprints:StreamerSendFile ``

Отправляет указанный файл через канал данных подключения партнёра WebRTC. Расширение и тип MIME используются для восстановления файла на фронтенде

@param       StreamerId              Использование модуля загрузки при отправке данных
@param   FilePath        Путь к файлу, который будет отправлен
@param   MimeType        Тип MIME файла. Используется для восстановления файлов на фронтенде
@param   FileExtension   Расширение файла. Используется для восстановления файла на фронтенде

`` /Script/PixelStreaming.PixelStreamingBlueprints:StreamerSendFile ``

## `` PixelStreamingBlueprints:StreamerSendFileAsByteArray ``

Отправляет указанный массив байтов через канал данных подключения партнёра WebRTC. Расширение и тип MIME используются для восстановления файла на фронтенде

@param       StreamerId              Использование модуля загрузки при отправке данных
@param   ByteArray       Необработанные данные, которые будут отправлены по каналу передачи данных
@param   MimeType        Тип MIME файла. Используется для восстановления на переднем конце
@param   FileExtension   Расширение файла. Используется для восстановления файла на фронтенде

`` /Script/PixelStreaming.PixelStreamingBlueprints:StreamerSendFileAsByteArray ``

## `` PixelStreamingBlueprints:StreamerSetPlayerLayerPreference ``

Установить предпочтение слоя для определённого игрока.
@param StreamerId            Модуль загрузки, к которому принадлежит игрок
@param PlayerId                      Идентификатор игрока, для которого нужно установить предпочтение слоя.
@param SpatialLayerId        Идентификатор пространственного слоя
@param TemporalLayerId       Идентификатор временного слоя

`` /Script/PixelStreaming.PixelStreamingBlueprints:StreamerSetPlayerLayerPreference ``

## `` PixelStreamingBlueprints:StreamerUnfreezeStream ``

Разморозить потоковую передачу пикселей
@param StreamerId            Идентификатор модуля загрузки, который нужно разморозить.

`` /Script/PixelStreaming.PixelStreamingBlueprints:StreamerUnfreezeStream ``

## `` PixelStreamingBlueprints:UnfreezeFrame ``

Разморозить потоковую передачу пикселей

`` /Script/PixelStreaming.PixelStreamingBlueprints:UnfreezeFrame ``

## `` PixelStreamingInput:AddJsonStringValue ``

Вспомогательная функция для добавления строкового поля в дескриптор JSON. Создаёт
новый дескриптор, который затем может быть связан для добавления дополнительных строковых полей.
@param Descriptor — Начальный дескриптор JSON, который может быть изначально пуст.
@param FieldName — Название поля для добавления в JSON.
@param StringValue — Значение строки, связанное с названием поля.
@param NewDescriptor — Дескриптор JSON с добавленным строковым полем.
@param Success — Принимает значение true, если строковое поле может быть успешно добавлено.

`` /Script/PixelStreaming.PixelStreamingInput:AddJsonStringValue ``

## `` PixelStreamingInput:GetJsonStringValue ``

Вспомогательная функция для извлечения строкового поля из дескриптора JSON
взаимодействия интерфейса по названию его поля.
Название поля может быть иерархическим, разделённым точкой. Например,
чтобы обратиться к значению ширины приведённой выше команды разрешения, следует ввести
"Разрешение.Ширина", чтобы получить значение ширины.
@param Descriptor — Дескриптор JSON взаимодействия интерфейса.
@param FieldName — Название поля для поиска в JSON.
@param StringValue — Значение строки, связанное с названием поля.
@param Success — Принимает значение true, если поле существует в данных JSON.

`` /Script/PixelStreaming.PixelStreamingInput:GetJsonStringValue ``

## `` PixelStreamingInput:SendPixelStreamingResponse ``

Отправить ответ обратно источнику взаимодействий с интерфейсом.
@param Descriptor — Строка типового дескриптора.

`` /Script/PixelStreaming.PixelStreamingInput:SendPixelStreamingResponse ``

