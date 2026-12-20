# LinearTimecode

[Все модули](README.md)

## `` DropTimecodeToStringConversion:Conv_DropTimecodeToString ``

Преобразовать структуру временного кода в строку

`` /Script/LinearTimecode.DropTimecodeToStringConversion:Conv_DropTimecodeToString ``

## `` LinearTimecodeComponent:GetDropFrameNumber ``

Получить номер кадра
@return Номер кадра

`` /Script/LinearTimecode.LinearTimecodeComponent:GetDropFrameNumber ``

## `` LinearTimecodeComponent:GetDropTimeCodeFrameNumber ``

Преобразовать временной код пропуска в номер кадра
@param Timecode — Используется для обращения к частоте кадров и флагу пропуска
@param FrameNumber — Возвращённый расчётный номер кадра

`` /Script/LinearTimecode.LinearTimecodeComponent:GetDropTimeCodeFrameNumber ``

## `` LinearTimecodeComponent:SetDropTimecodeFrameNumber ``

Преобразовать номер кадра во временной код пропущенного кадра
@param Timecode — Используется для обращения к частоте кадров и флагу пропуска
@param FrameNumber — Номер кадра, устанавливаемый в возвращаемом временном коде.
@param OutTimecode — Возвращаемый код пропущенного кадра

`` /Script/LinearTimecode.LinearTimecodeComponent:SetDropTimecodeFrameNumber ``

