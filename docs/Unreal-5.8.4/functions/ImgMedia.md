# ImgMedia

[Все модули](README.md)

## `` ImgMediaSource:AddTargetObject ``

Не поддерживается. Регистрация видимости тайлов перемещена в FMediaTextureTracker; потребители
заполняют FMediaTextureTrackerObject::TileVisibilityProvider (или устаревшие поля перечисления)
напрямую, вместо регистрации акторов относительно источника. Эта функция теперь ничего не делает.

@param InActor Игнорируется.

Результат — `` void ``.

Категория — ImgMedia|ImgMediaSource.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InActor `` | `` AActor* `` | — | — |

`` /Script/ImgMedia.ImgMediaSource:AddTargetObject ``

## `` ImgMediaSource:GetProxies ``

Получить названия доступных каталогов прокси.

@param OutProxies Содержит названия доступных каталогов прокси (при наличии таковых).
@see См. GetSequencePath

Результат — `` void ``.

Категория — ImgMedia|ImgMediaSource.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutProxies `` | `` TArray<FString> `` | out | — |

`` /Script/ImgMedia.ImgMediaSource:GetProxies ``

## `` ImgMediaSource:GetSequencePath ``

Получить путь к каталогу последовательности изображений для воспроизведения. Поддерживаемые жетоны будут развёрнуты.

@return Путь к файлу.
@see SetSequencePath

Результат — `` FString ``.

Категория — ImgMedia|ImgMediaSource.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ImgMedia.ImgMediaSource:GetSequencePath ``

## `` ImgMediaSource:RemoveTargetObject ``

Не поддерживается. Сопряжение с AddTargetObject; теперь это пустая операция по той же причине.

@param InActor Игнорируется.

Результат — `` void ``.

Категория — ImgMedia|ImgMediaSource.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InActor `` | `` AActor* `` | — | — |

`` /Script/ImgMedia.ImgMediaSource:RemoveTargetObject ``

## `` ImgMediaSource:SetSequencePath ``

Задать путь к каталогу последовательности изображений, представляемому этим источником.

@param Path Путь к файлу изображения в нужном каталоге.
@see GetSequencePath

Результат — `` void ``.

Категория — ImgMedia|ImgMediaSource.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Path `` | `` FString `` | — | — |

`` /Script/ImgMedia.ImgMediaSource:SetSequencePath ``

## `` ImgMediaSource:SetTokenizedSequencePath ``

Задать путь к каталогу последовательности изображений, представляемому этим источником.

@param Path Путь к нужному каталогу последовательности изображений. Может содержать поддерживаемые жетоны.
@see GetSequencePath

Результат — `` void ``.

Категория — ImgMedia|ImgMediaSource.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Path `` | `` FString `` | — | — |

`` /Script/ImgMedia.ImgMediaSource:SetTokenizedSequencePath ``

