# AudioCapture

[Все модули](README.md)

## `` AudioCapture:GetAudioCaptureDeviceInfo ``

Возвращает информацию об устройстве звукозаписи

Результат — `` bool ``.

Категория — AudioCapture.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutInfo `` | `` FAudioCaptureDeviceInfo `` | out | — |

`` /Script/AudioCapture.AudioCapture:GetAudioCaptureDeviceInfo ``

## `` AudioCapture:IsCapturingAudio ``

Возвращает значение true при захвате аудио

Результат — `` bool ``.

Категория — AudioCapture.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AudioCapture.AudioCapture:IsCapturingAudio ``

## `` AudioCapture:StartCapturingAudio ``

Запускает захват аудио

Результат — `` void ``.

Категория — AudioCapture.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AudioCapture.AudioCapture:StartCapturingAudio ``

## `` AudioCapture:StopCapturingAudio ``

Останавливает захват аудио

Результат — `` void ``.

Категория — AudioCapture.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AudioCapture.AudioCapture:StopCapturingAudio ``

## `` AudioCaptureBlueprintLibrary:Conv_AudioInputDeviceInfoToString ``

Возвращает информацию об устройстве в удобочитаемом формате
@param info — информация об аудиоустройстве для распечатки
@return Возвращает данные в формате строки

Результат — `` FString ``.

Категория — Audio.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` info `` | `` FAudioInputDeviceInfo `` | out, reference, const | — |

`` /Script/AudioCapture.AudioCaptureBlueprintLibrary:Conv_AudioInputDeviceInfoToString ``

## `` AudioCaptureBlueprintLibrary:GetAvailableAudioInputDevices ``

Получает информацию о всех доступных в системе устройствах вывода звука
@param OnObtainDevicesEvent — событие, происходящее, когда извлекается информация о конечных аудиоустройствах

Результат — `` void ``.

Категория — Audio.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` OnObtainDevicesEvent `` | `` FOnAudioInputDevicesObtained `` | out, reference, const | — |

`` /Script/AudioCapture.AudioCaptureBlueprintLibrary:GetAvailableAudioInputDevices ``

## `` AudioCaptureFunctionLibrary:CreateAudioCapture ``

В метаданных движка назначение этой функции не описано.

Результат — `` UAudioCapture* ``.

Категория — Audio Capture.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/AudioCapture.AudioCaptureFunctionLibrary:CreateAudioCapture ``

## `` OnAudioInputDevicesObtained__DelegateSignature ``

Called when a list of all available audio devices is retrieved

Результат — `` void ``.

Флаги — Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AvailableDevices `` | `` TArray<FAudioInputDeviceInfo> `` | out, reference, const | — |

`` /Script/AudioCapture.OnAudioInputDevicesObtained__DelegateSignature ``

