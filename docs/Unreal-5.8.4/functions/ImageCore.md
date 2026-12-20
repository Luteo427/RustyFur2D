# ImageCore

[Все модули](README.md)

## `` SharedImageConstRefBlueprintFns:GetHeight ``

Если изображение недействительно, возвращается –1.

Результат — `` int32 ``.

Категория — SharedImage.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Image `` | `` FSharedImageConstRefBlueprint `` | out, reference, const | — |

`` /Script/ImageCore.SharedImageConstRefBlueprintFns:GetHeight ``

## `` SharedImageConstRefBlueprintFns:GetPixelLinearColor ``

Возвращает значение цвета заданного пикселя. Если положение ввода недействительно, формат недопустим
или ссылка не установлена, bValid будет иметь значение false, и функция вернёт FailureColor. Цвет
преобразуется с использованием гамма-пространства изображения в линейное пространство.

Не используйте данный параметр для полной обработки изображений, так как это будет происходить очень медленно. Обратитесь в службу поддержки в случае необходимости такой
функциональности.

Результат — `` FLinearColor ``.

Категория — SharedImage.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Image `` | `` FSharedImageConstRefBlueprint `` | out, reference, const | — |
| `` X `` | `` int32 `` | — | — |
| `` Y `` | `` int32 `` | — | — |
| `` bValid `` | `` bool `` | out | — |
| `` FailureColor `` | `` FLinearColor `` | — | `` (R=0.000000,G=0.000000,B=0.000000,A=1.000000) `` |

`` /Script/ImageCore.SharedImageConstRefBlueprintFns:GetPixelLinearColor ``

## `` SharedImageConstRefBlueprintFns:GetPixelValue ``

Возвращает значение текстуры для заданного пикселя в виде вектора с плавающей запятой. Если положение ввода недействительно, формат недопустим
или ссылка не установлена, bValid будет иметь значение false, и функция вернёт FVector4(0,0,0,0).

Значения пикселей возвращаются напрямую, без гамма-преобразования, что позволяет использовать таблицы поиска. Также обратите внимание, что
8-битные форматы, которые обычно нормализуются в диапазоне 0..1, возвращают свои значения непосредственно в диапазоне 0..256.

Поддерживаются все форматы изображений.

G8 копируется в X/Y/Z/1.
R16/R32 возвращается как R/0/0/1.

Не используйте данный параметр для полной обработки изображений, так как это будет происходить очень медленно. Обратитесь в службу поддержки в случае необходимости такой
функциональности.

Результат — `` FVector4f ``.

Категория — SharedImage.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Image `` | `` FSharedImageConstRefBlueprint `` | out, reference, const | — |
| `` X `` | `` int32 `` | — | — |
| `` Y `` | `` int32 `` | — | — |
| `` bValid `` | `` bool `` | out | — |

`` /Script/ImageCore.SharedImageConstRefBlueprintFns:GetPixelValue ``

## `` SharedImageConstRefBlueprintFns:GetSize ``

Если изображение недействительно, возвращается (–1, –1)

Результат — `` FVector2f ``.

Категория — SharedImage.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Image `` | `` FSharedImageConstRefBlueprint `` | out, reference, const | — |

`` /Script/ImageCore.SharedImageConstRefBlueprintFns:GetSize ``

## `` SharedImageConstRefBlueprintFns:GetWidth ``

Если изображение недействительно, возвращается –1.

Результат — `` int32 ``.

Категория — SharedImage.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Image `` | `` FSharedImageConstRefBlueprint `` | out, reference, const | — |

`` /Script/ImageCore.SharedImageConstRefBlueprintFns:GetWidth ``

## `` SharedImageConstRefBlueprintFns:IsValid ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — SharedImage.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Image `` | `` FSharedImageConstRefBlueprint `` | out, reference, const | — |

`` /Script/ImageCore.SharedImageConstRefBlueprintFns:IsValid ``

