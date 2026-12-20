# TextToSpeech

[Все модули](README.md)

## `` TextToSpeechEngineSubsystem:ActivateAllChannels ``

Активирует все каналы преобразования текста в речь для приёма запросов на выполнение функций преобразования текста в речь.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:ActivateAllChannels ``

## `` TextToSpeechEngineSubsystem:ActivateChannel ``

Активирует канал преобразования текста в речь для приёма запросов на выполнение функций преобразования текста в речь.
Если указанного идентификатора канала не существует, ничего не произойдёт.
@param InChannelId Идентификатор канала для активации.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:ActivateChannel ``

## `` TextToSpeechEngineSubsystem:AddCustomChannel ``

Создаёт новый канал преобразования текста в речь, в котором запросы преобразования текста в речь выполняются пользовательским классом преобразования текста в речь на C++.
Если не указан пользовательский класс преобразования текста в речь, который будет использоваться, следует использовать AddDefaultChannel.
Канал не добавится, если идентификатор канала не уникален или если пользователь не указал пользовательский класс преобразования текста в речь, который будет использоваться в ITextToSpeechModule.
Для использования функций преобразования текста в речь новые добавленные каналы должны быть активированы.
@see ITextToSpeechModule, AddDefaultChannel, ActivateChannel, ActivateAllChannels

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:AddCustomChannel ``

## `` TextToSpeechEngineSubsystem:AddDefaultChannel ``

Создаёт новый канал для запросов преобразования текста в речь, которые будут отправляться в класс преобразования текста в речь платформы на C++.
Канал не будет создан, если предоставленный идентификатор канала не является уникальным.
Для использования функций преобразования текста в речь новые добавленные каналы должны быть активированы.
Если необходимо готовое решение по поддержке преобразования текста в речь, скорее всего, это самый подходящий метод создания канала.
@param InChannelId Идентификатор канала для добавления
@see ActivateChannel, ActivateAllChannels

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:AddDefaultChannel ``

## `` TextToSpeechEngineSubsystem:DeactivateAllChannels ``

Деактивирует все каналы преобразования текста в речь, в результате чего все запросы на функции преобразования текста в речь будут безрезультатными.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:DeactivateAllChannels ``

## `` TextToSpeechEngineSubsystem:DeactivateChannel ``

Деактивирует канал преобразования текста в речь и останавливает все озвученные строки в этом канале. Будущие запросы функций преобразования текста в речь будут безрезультатными.
Если указанного идентификатора канала не существует, ничего не произойдёт.
@param InChannelId Идентификатор деактивируемого канала.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:DeactivateChannel ``

## `` TextToSpeechEngineSubsystem:DoesChannelExist ``

Возвращает значение true, если существует канал преобразования текста в речь, связанный с идентификатором канала. В противном случае функция возвращает false.
@param InChannelId Идентификатор канала для проверки его связи с каналом.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:DoesChannelExist ``

## `` TextToSpeechEngineSubsystem:GetNumChannels ``

Возвращает количество каналов текста в речи, которые были добавлены.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:GetNumChannels ``

## `` TextToSpeechEngineSubsystem:GetRateOnChannel ``

Возвращает текущую скорость речи для озвучивания строк на канале преобразования текста в речь. Значение от 0,0 до 1,0.
Если предоставленный идентификатор канала не существует, возвращается значение 0.0f.
@param InChannelId Идентификатор канала, откуда получают скорость речи.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:GetRateOnChannel ``

## `` TextToSpeechEngineSubsystem:GetVolumeOnChannel ``

Возвращает текущий уровень громкости озвучивания строк на канале преобразования текста в речь.  Значение находится в диапазоне от 0.0f до 1.0f.
Если предоставленный идентификатор канала не существует, возвращается значение 0.0f.
@param InChannelId Идентификатор канала для получения уровня громкости.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:GetVolumeOnChannel ``

## `` TextToSpeechEngineSubsystem:IsChannelActive ``

Возвращает true, если канал синтеза речи активен, в противном случае возвращает false.
@param InChannelId Идентификатор канала для проверки его активности.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:IsChannelActive ``

## `` TextToSpeechEngineSubsystem:IsChannelMuted ``

Возвращает true, если канал синтеза речи заглушен, в противном случае возвращает false.
@param InChannelId Идентификатор канала для проверки его статуса заглушения.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:IsChannelMuted ``

## `` TextToSpeechEngineSubsystem:IsSpeakingOnChannel ``

Возвращает true, когда целевой канал синтезирования речи выполняет свою функцию, в противном случае возвращает false.
@param InChannelId Идентификатор канала для проверки произношения строки.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:IsSpeakingOnChannel ``

## `` TextToSpeechEngineSubsystem:MuteChannel ``

Заглушает звук в канале преобразования текста в речь так, чтобы ни одна строка в этом канале не озвучивалась.
Если звук в запрошенном канале уже заглушён, ничего не произойдёт.
@param InChannelId Идентификатор канала, в котором заглушается звук.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:MuteChannel ``

## `` TextToSpeechEngineSubsystem:RemoveAllChannels ``

Удаляет все каналы преобразования текста в речь, предотвращая дальнейшие запросы на выполнение функций преобразования текста в речь на всех каналах.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:RemoveAllChannels ``

## `` TextToSpeechEngineSubsystem:RemoveChannel ``

Удаляет канал преобразования текста в речь, предотвращая все дальнейшие запросы на выполнение функций преобразования текста в речь из этого канала.
Если указанного идентификатора канала не существует, ничего не произойдёт.
@param InChannelId Идентификатор удаляемого канала.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:RemoveChannel ``

## `` TextToSpeechEngineSubsystem:SetRateOnChannel ``

Задаёт текущую скорость речи для озвучивания строк на канале преобразования текста в речь.
Если указанного канала не существует, ничего не произойдёт.
@param InChannelId Идентификатор канала, для которого задаётся скорость речи.
@param InRate — Задаваемая скорость речи для канала. Значение будет ограничено диапазоном от 0.0f до 1.0f.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:SetRateOnChannel ``

## `` TextToSpeechEngineSubsystem:SetVolumeOnChannel ``

Задаёт уровень громкости озвучивания строк на канале преобразования текста в речь.
Если указанного идентификатора канала не существует, ничего не произойдёт.
@param InChannelId Идентификатор канала для настройки.
@param InVolume Уровень громкости, который будет установлен на канале. Значение будет ограничено диапазоном от 0.0f до 1.0f.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:SetVolumeOnChannel ``

## `` TextToSpeechEngineSubsystem:SpeakOnChannel ``

Немедленно асинхронно озвучивает запрошенную строку на выбранном канале преобразования текста в речь, прерывая строку, которая уже озвучивается на таком канале.
Если указанного идентификатора канала не существует, озвучивание не будет выполнено.
Перед выполнением этой функции необходимо добавить и активировать канал преобразования текста в речь.
Чтобы создать стандартный канал преобразования текста в речь платформы, необходимо использовать AddDefaultChannel.
Чтобы создать пользовательский канал преобразования текста в речь с пользовательским классом на C++, необходимо использовать AddCustomChannel.
Эта функция не предназначена для длинных строк, охватывающих несколько предложений или абзацев.
@param InChannelId Идентификатор канала для озвучивания.
@param InStringToSpeak Строка для озвучивания на запрошенном канале.
@see AddDefaultChannel, AddCustomChannel, ActivateChannel, ActivateAllChannels

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:SpeakOnChannel ``

## `` TextToSpeechEngineSubsystem:StopSpeakingOnAllChannels ``

Немедленно прекращает воспроизведение строк на всех каналах преобразования текста в речь.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:StopSpeakingOnAllChannels ``

## `` TextToSpeechEngineSubsystem:StopSpeakingOnChannel ``

Немедленно прекращает воспроизведение любой воспроизводимой сейчас строки на канале.
Если указанного идентификатора канала не существует, ничего не произойдёт.
@param InChannelId Идентификатор канала, на котором следует остановить речь.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:StopSpeakingOnChannel ``

## `` TextToSpeechEngineSubsystem:UnmuteChannel ``

Включает звук в канале преобразования текста в речь так, чтобы каждая строка в этом канале озвучивалась.
Если звук в запрошенном канале уже включён, ничего не произойдёт.
       @param InChannelId Идентификатор канала, в котором включается звук.

`` /Script/TextToSpeech.TextToSpeechEngineSubsystem:UnmuteChannel ``

