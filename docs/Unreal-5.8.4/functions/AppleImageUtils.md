# AppleImageUtils

[Все модули](README.md)

## `` AppleImageConversionDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ConversionResult `` | `` FAppleImageUtilsImageConversionResult `` | out, reference, const | — |

`` /Script/AppleImageUtils.AppleImageConversionDelegate__DelegateSignature ``

## `` AppleImageUtilsBaseAsyncTaskBlueprintProxy:CreateProxyObjectForConvertToHEIF ``

Конвертирует изображение в массив данных HEIF в порядке выполнения фоновой задачи

@param SourceImage Сжимаемое изображение
@param Quality Уровень качества после сжатия
@param bWantColor Файл HEIF является цветным (true) или монохромным (false)
@param bUseGpu Для сжатия использовать графический (true) или центральный (false) процессор
@param Scale Масштабировать изображение перед конвертацией. По умолчанию: не масштабировать
@param Rotate Направление поворота изображения в процессе конвертации. По умолчанию: нет

Результат — `` UAppleImageUtilsBaseAsyncTaskBlueprintProxy* ``.

Категория — Image Conversion.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceImage `` | `` UTexture* `` | — | — |
| `` Quality `` | `` int32 `` | — | `` 85 `` |
| `` bWantColor `` | `` bool `` | — | `` true `` |
| `` bUseGpu `` | `` bool `` | — | `` true `` |
| `` Scale `` | `` float `` | — | `` 1.000000 `` |
| `` Rotate `` | `` ETextureRotationDirection `` | — | `` None `` |

`` /Script/AppleImageUtils.AppleImageUtilsBaseAsyncTaskBlueprintProxy:CreateProxyObjectForConvertToHEIF ``

## `` AppleImageUtilsBaseAsyncTaskBlueprintProxy:CreateProxyObjectForConvertToJPEG ``

Конвертирует изображение в массив данных JPEG в порядке выполнения фоновой задачи

@param SourceImage Сжимаемое изображение
@param Quality Уровень качества после сжатия
@param bWantColor Файл JPEG является цветным (true) или монохромным (false)
@param bUseGpu Для сжатия использовать графический (true) или центральный (false) процессор
@param Scale Масштабировать изображение перед конвертацией. По умолчанию: не масштабировать
@param Rotate Направление поворота изображения в процессе конвертации. По умолчанию: нет

Результат — `` UAppleImageUtilsBaseAsyncTaskBlueprintProxy* ``.

Категория — Image Conversion.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceImage `` | `` UTexture* `` | — | — |
| `` Quality `` | `` int32 `` | — | `` 85 `` |
| `` bWantColor `` | `` bool `` | — | `` true `` |
| `` bUseGpu `` | `` bool `` | — | `` true `` |
| `` Scale `` | `` float `` | — | `` 1.000000 `` |
| `` Rotate `` | `` ETextureRotationDirection `` | — | `` None `` |

`` /Script/AppleImageUtils.AppleImageUtilsBaseAsyncTaskBlueprintProxy:CreateProxyObjectForConvertToJPEG ``

## `` AppleImageUtilsBaseAsyncTaskBlueprintProxy:CreateProxyObjectForConvertToPNG ``

Конвертирует изображение в массив данных TIFF в порядке выполнения фоновой задачи

@param SourceImage Сжимаемое изображение
@param Quality Уровень качества после сжатия
@param bWantColor Файл PNG является цветным (true) или монохромным (false)
@param bUseGpu Для сжатия использовать графический (true) или центральный (false) процессор
@param Scale Масштабировать изображение перед конвертацией. По умолчанию: не масштабировать
@param Rotate Направление поворота изображения в процессе конвертации. По умолчанию: нет

Результат — `` UAppleImageUtilsBaseAsyncTaskBlueprintProxy* ``.

Категория — Image Conversion.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceImage `` | `` UTexture* `` | — | — |
| `` bWantColor `` | `` bool `` | — | `` true `` |
| `` bUseGpu `` | `` bool `` | — | `` true `` |
| `` Scale `` | `` float `` | — | `` 1.000000 `` |
| `` Rotate `` | `` ETextureRotationDirection `` | — | `` None `` |

`` /Script/AppleImageUtils.AppleImageUtilsBaseAsyncTaskBlueprintProxy:CreateProxyObjectForConvertToPNG ``

## `` AppleImageUtilsBaseAsyncTaskBlueprintProxy:CreateProxyObjectForConvertToTIFF ``

Конвертирует изображение в массив данных TIFF в порядке выполнения фоновой задачи

@param SourceImage Сжимаемое изображение
@param Quality Уровень качества после сжатия
@param bWantColor Файл TIFF является цветным (true) или монохромным (false)
@param bUseGpu Для сжатия использовать графический (true) или центральный (false) процессор
@param Scale Масштабировать изображение перед конвертацией. По умолчанию: не масштабировать
@param Rotate Направление поворота изображения в процессе конвертации. По умолчанию: нет

Результат — `` UAppleImageUtilsBaseAsyncTaskBlueprintProxy* ``.

Категория — Image Conversion.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceImage `` | `` UTexture* `` | — | — |
| `` bWantColor `` | `` bool `` | — | `` true `` |
| `` bUseGpu `` | `` bool `` | — | `` true `` |
| `` Scale `` | `` float `` | — | `` 1.000000 `` |
| `` Rotate `` | `` ETextureRotationDirection `` | — | `` None `` |

`` /Script/AppleImageUtils.AppleImageUtilsBaseAsyncTaskBlueprintProxy:CreateProxyObjectForConvertToTIFF ``

