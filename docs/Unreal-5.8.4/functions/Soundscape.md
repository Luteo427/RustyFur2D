# Soundscape

[Все модули](README.md)

## `` ActiveSoundscapeColor:IsPlaying ``

Воспроизводится

`` /Script/Soundscape.ActiveSoundscapeColor:IsPlaying ``

## `` ActiveSoundscapeColor:OnSoundscapeColorParameterChange ``

Функция, привязанная к делегату изменения параметра

`` /Script/Soundscape.ActiveSoundscapeColor:OnSoundscapeColorParameterChange ``

## `` ActiveSoundscapeColor:Play ``

Воспроизвести активный цвет Soundscape

`` /Script/Soundscape.ActiveSoundscapeColor:Play ``

## `` ActiveSoundscapeColor:Stop ``

Остановить активный цвет Soundscape

`` /Script/Soundscape.ActiveSoundscapeColor:Stop ``

## `` ActiveSoundscapeColor:UpdateSoundscapeColor ``

Вызов обновления таймера

`` /Script/Soundscape.ActiveSoundscapeColor:UpdateSoundscapeColor ``

## `` ActiveSoundscapeColorVoice:StopLimitedDurationVoice ``

Таймер ограниченной длительности

`` /Script/Soundscape.ActiveSoundscapeColorVoice:StopLimitedDurationVoice ``

## `` SoundscapeBPFunctionLibrary:SpawnSoundscapeColor ``

Создаёт, но не воспроизводит новый агент стихии в Soundscape. Возвращает значение true, если создание прошло успешно. Можно вызвать функцию "Воспроизвести" для полученного активного цвета Soundscape

`` /Script/Soundscape.SoundscapeBPFunctionLibrary:SpawnSoundscapeColor ``

## `` SoundscapeBPFunctionLibrary:SpawnSoundscapePalette ``

Создаёт новый агент палитры Soundscape. Возвращает значение true, если создание прошло успешно.

`` /Script/Soundscape.SoundscapeBPFunctionLibrary:SpawnSoundscapePalette ``

## `` SoundscapeColorPointHashMap:AddColorPointArrayToHash ``

Возвращает значение true, если к хешу добавлена ColorPoint, и false, если не добавлена (местоположение за пределами границ хеша)

`` /Script/Soundscape.SoundscapeColorPointHashMap:AddColorPointArrayToHash ``

## `` SoundscapeColorPointHashMap:AddColorPointToHash ``

Возвращает значение true, если к хешу добавлена ColorPoint, и false, если не добавлена (местоположение за пределами границ хеша)

`` /Script/Soundscape.SoundscapeColorPointHashMap:AddColorPointToHash ``

## `` SoundscapeColorPointHashMap:CalculateHashIndex ``

Вычисляет индекс хеша

`` /Script/Soundscape.SoundscapeColorPointHashMap:CalculateHashIndex ``

## `` SoundscapeColorPointHashMap:ClearHash ``

Очищает хеш-карту

`` /Script/Soundscape.SoundscapeColorPointHashMap:ClearHash ``

## `` SoundscapeColorPointHashMap:InitializeHash ``

Очищает и инициализирует карту хеша, задаёт размер решётки равным HashCellWidth в единицах Uunits

`` /Script/Soundscape.SoundscapeColorPointHashMap:InitializeHash ``

## `` SoundscapeColorPointHashMap:NumColorPointsInCell ``

Возвращает количество точек цвета в ячейке, содержащей расположение

`` /Script/Soundscape.SoundscapeColorPointHashMap:NumColorPointsInCell ``

## `` SoundscapeColorPointHashMap:SetGridCenterpoint ``

Устанавливает центральную точку решётки в местоположении

`` /Script/Soundscape.SoundscapeColorPointHashMap:SetGridCenterpoint ``

## `` SoundscapeSubsystem:AddColorPointCollection ``

Добавляет коллекцию точек цвета в подсистему, возвращает true в случае успешного выполнения

`` /Script/Soundscape.SoundscapeSubsystem:AddColorPointCollection ``

## `` SoundscapeSubsystem:CheckColorPointDensity ``

Проверить плотность точек цвета для ячейки местоположения

`` /Script/Soundscape.SoundscapeSubsystem:CheckColorPointDensity ``

## `` SoundscapeSubsystem:RemoveColorPointCollection ``

Удалить коллекцию точек цвета из подсистемы, возвращает true в случае успешного выполнения

`` /Script/Soundscape.SoundscapeSubsystem:RemoveColorPointCollection ``

