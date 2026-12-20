# ImageWriteQueue

[Все модули](README.md)

## `` ImageWriteBlueprintLibrary:ExportToDisk ``

Экспортировать указанную текстуру на диск

@param Texture         Текстура или динамическая текстура для экспорта
@param Filename        Имя файла для сохранения на диске
@param Options         Параметры, определяющие различные настройки экспорта

Результат — `` void ``.

Категория — Texture.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Texture `` | `` UTexture* `` | — | — |
| `` Filename `` | `` FString `` | — | — |
| `` Options `` | `` FImageWriteOptions `` | out, reference, const | — |

`` /Script/ImageWriteQueue.ImageWriteBlueprintLibrary:ExportToDisk ``

## `` OnImageWriteComplete__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSuccess `` | `` bool `` | — | — |

`` /Script/ImageWriteQueue.OnImageWriteComplete__DelegateSignature ``

