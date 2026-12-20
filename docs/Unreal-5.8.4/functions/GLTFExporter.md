# GLTFExporter

[Все модули](README.md)

## `` GLTFExportOptions:ResetToDefault ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — General.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GLTFExporter.GLTFExportOptions:ResetToDefault ``

## `` GLTFExporter:ExportToGLTF ``

Экспортировать указанный объект в файл glTF (.gltf или .glb)

@param Object          Экспортируемый объект (поддерживаемые типы: UMaterialInterface, UStaticMesh, USkeletalMesh, UWorld, UAnimSequence, ULevelSequence, ULevelVariantSets). Если значение не задано, по умолчанию будет использоваться текущий активный мир.
@param FilePath        Имя файла для сохранения на диске. Связанные текстуры и бинарные файлы сохранятся в одной папке, если расширение файла не .glb - что приводит к созданию автономного бинарного файла.
@param Options         Различные параметры экспорта. Если значение не задано, по умолчанию будут использоваться пользовательские настройки редактора проекта.
@param SelectedActors  Набор акторов для экспорта, если экспортируемый объект является UWorld. При пустом наборе экспортируются все акторы.
@param OutMessages     Сообщения журнала, созданные после экспорта.

@returnt Возвращает "true", если объект был успешно экспортирован

Результат — `` bool ``.

Категория — Miscellaneous.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Object `` | `` UObject* `` | — | — |
| `` FilePath `` | `` FString `` | — | — |
| `` Options `` | `` UGLTFExportOptions* `` | const | — |
| `` SelectedActors `` | `` TSet<AActor*> `` | out, reference, const | — |
| `` OutMessages `` | `` FGLTFExportMessages `` | out | — |

`` /Script/GLTFExporter.GLTFExporter:ExportToGLTF ``

## `` GLTFProxyOptions:ResetToDefault ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — General.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/GLTFExporter.GLTFProxyOptions:ResetToDefault ``

