# SlateRHIRenderer

[Все модули](README.md)

## `` SlateFontBlueprintLibrary:MakeSlateFontInfo ``

TODO: добавить устаревание на втором этапе, чтобы упростить процесс миграции
 UFUNCTION(BlueprintPure, Category = "Slate Font", meta = (DeprecatedFunction, DeprecationMessage = "MakeSlateFontInfo from SlateFontBlueprintLibrary has been deprecated, use MakeSlateFontInfo from SlateFontInfoBlueprintLibrary instead."))

Результат — `` FSlateFontInfo ``.

Категория — Slate Font.

Флаги — Final, RequiredAPI, Native, Static, Private, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FontObject `` | `` UObject* `` | const | — |
| `` FontMaterial `` | `` UObject* `` | — | — |
| `` OutlineSettings `` | `` FFontOutlineSettings `` | — | — |
| `` TypefaceFontName `` | `` FName `` | — | — |
| `` Size `` | `` float `` | — | `` 24.000000 `` |
| `` LetterSpacing `` | `` int32 `` | — | `` 0 `` |
| `` SkewAmount `` | `` float `` | — | `` 0.000000 `` |
| `` bForceMonospaced `` | `` bool `` | — | `` false `` |
| `` bMaterialIsStencil `` | `` bool `` | — | `` false `` |
| `` MonospacedWidth `` | `` float `` | — | `` 1.000000 `` |

`` /Script/SlateRHIRenderer.SlateFontBlueprintLibrary:MakeSlateFontInfo ``

## `` SlateRHIRendererSettings:GetMutableSlatePostSetting ``

Получить структуру настроек конкретного индекса буфера постобработки

Результат — `` FSlatePostSettings ``.

Категория — SlateFX.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPostBufferBit `` | `` ESlatePostRT `` | — | — |

`` /Script/SlateRHIRenderer.SlateRHIRendererSettings:GetMutableSlatePostSetting ``

## `` SlateRHIRendererSettings:GetSlatePostSetting ``

Получить структуру настроек конкретного индекса буфера постобработки

Результат — `` FSlatePostSettings ``.

Категория — SlateFX.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPostBufferBit `` | `` ESlatePostRT `` | — | — |

`` /Script/SlateRHIRenderer.SlateRHIRendererSettings:GetSlatePostSetting ``

