# Paper2D

[Все модули](README.md)

## `` FlipbookFinishedPlaySignature__DelegateSignature ``

Event for a non-looping flipbook finishing play

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/Paper2D.FlipbookFinishedPlaySignature__DelegateSignature ``

## `` PaperFlipbook:GetKeyFrameIndexAtTime ``

Возвращает индекс опорного кадра, охватывающего указанное время (в секундах) или INDEX_NONE, если он не существует.
Если для bClampToEnds установлено значение "true", он будет выбирать первый или последний опорный кадр, если время вышло из диапазона.

Результат — `` int32 ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Time `` | `` float `` | — | — |
| `` bClampToEnds `` | `` bool `` | — | `` false `` |

`` /Script/Paper2D.PaperFlipbook:GetKeyFrameIndexAtTime ``

## `` PaperFlipbook:GetNumFrames ``

Возвращает общее количество кадров

Результат — `` int32 ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Paper2D.PaperFlipbook:GetNumFrames ``

## `` PaperFlipbook:GetNumKeyFrames ``

Возвращает количество опорных кадров

Результат — `` int32 ``.

Категория — Sprite.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Paper2D.PaperFlipbook:GetNumKeyFrames ``

## `` PaperFlipbook:GetSpriteAtFrame ``

Возвращает спрайт по указанному индексу ключевого кадра или nullptr, если таковой не существует

Результат — `` UPaperSprite* ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FrameIndex `` | `` int32 `` | — | — |

`` /Script/Paper2D.PaperFlipbook:GetSpriteAtFrame ``

## `` PaperFlipbook:GetSpriteAtTime ``

Возвращает спрайт по указанному времени (в секундах) или nullptr, если таковой не существует.
Если bClampToEnds — true, он будет выбирать первый или последний спрайт, если время вышло из диапазона.

Результат — `` UPaperSprite* ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Time `` | `` float `` | — | — |
| `` bClampToEnds `` | `` bool `` | — | `` false `` |

`` /Script/Paper2D.PaperFlipbook:GetSpriteAtTime ``

## `` PaperFlipbook:GetTotalDuration ``

Возвращает общую длительность (в секундах)

Результат — `` float ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Paper2D.PaperFlipbook:GetTotalDuration ``

## `` PaperFlipbook:IsValidKeyFrameIndex ``

Входит ли указанный индекс в действительный диапазон опорных кадров?

Результат — `` bool ``.

Категория — Sprite.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Index `` | `` int32 `` | — | — |

`` /Script/Paper2D.PaperFlipbook:IsValidKeyFrameIndex ``

## `` PaperFlipbookComponent:GetFlipbook ``

Получает кинеограф, используемый этим экземпляром.

Результат — `` UPaperFlipbook* ``.

Категория — Sprite.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/Paper2D.PaperFlipbookComponent:GetFlipbook ``

## `` PaperFlipbookComponent:GetFlipbookFramerate ``

Получить номинальную частоту кадров, с которой будет воспроизводиться кинеограф (без учёта PlayRate), в кадрах в секунду

Результат — `` float ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Paper2D.PaperFlipbookComponent:GetFlipbookFramerate ``

## `` PaperFlipbookComponent:GetFlipbookLength ``

Получить длину кинеографа (в секундах)

Результат — `` float ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Paper2D.PaperFlipbookComponent:GetFlipbookLength ``

## `` PaperFlipbookComponent:GetFlipbookLengthInFrames ``

Получить длину кинеографа (в кадрах)

Результат — `` int32 ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Paper2D.PaperFlipbookComponent:GetFlipbookLengthInFrames ``

## `` PaperFlipbookComponent:GetPlayRate ``

Получить текущую скорость воспроизведения для этого кинеографа

Результат — `` float ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Paper2D.PaperFlipbookComponent:GetPlayRate ``

## `` PaperFlipbookComponent:GetPlaybackPosition ``

Получить текущее положение воспроизведения (в секундах) кинеографа

Результат — `` float ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Paper2D.PaperFlipbookComponent:GetPlaybackPosition ``

## `` PaperFlipbookComponent:GetPlaybackPositionInFrames ``

Получить текущее положение воспроизведения (в кадрах) кинеографа

Результат — `` int32 ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Paper2D.PaperFlipbookComponent:GetPlaybackPositionInFrames ``

## `` PaperFlipbookComponent:GetSpriteColor ``

Возвращает текущий цвет спрайта

Результат — `` FLinearColor ``.

Категория — Sprite.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/Paper2D.PaperFlipbookComponent:GetSpriteColor ``

## `` PaperFlipbookComponent:IsLooping ``

Получить значение, указывающее, использовать зацикливание или нет

Результат — `` bool ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Paper2D.PaperFlipbookComponent:IsLooping ``

## `` PaperFlipbookComponent:IsPlaying ``

Определяет, воспроизводится ли этот кинеограф.

Результат — `` bool ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Paper2D.PaperFlipbookComponent:IsPlaying ``

## `` PaperFlipbookComponent:IsReversing ``

Определить, происходит ли в данный момент обратное воспроизведение

Результат — `` bool ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Paper2D.PaperFlipbookComponent:IsReversing ``

## `` PaperFlipbookComponent:OnRep_SourceFlipbook ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Protected.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OldFlipbook `` | `` UPaperFlipbook* `` | — | — |

`` /Script/Paper2D.PaperFlipbookComponent:OnRep_SourceFlipbook ``

## `` PaperFlipbookComponent:Play ``

Начать воспроизведение кинеографа

Результат — `` void ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Paper2D.PaperFlipbookComponent:Play ``

## `` PaperFlipbookComponent:PlayFromStart ``

Начать воспроизведение кинеографа с начала

Результат — `` void ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Paper2D.PaperFlipbookComponent:PlayFromStart ``

## `` PaperFlipbookComponent:Reverse ``

Начать воспроизведение кинеографа в обратном порядке

Результат — `` void ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Paper2D.PaperFlipbookComponent:Reverse ``

## `` PaperFlipbookComponent:ReverseFromEnd ``

Начать воспроизведение кинеографа в обратном порядке с конца

Результат — `` void ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Paper2D.PaperFlipbookComponent:ReverseFromEnd ``

## `` PaperFlipbookComponent:SetFlipbook ``

Изменить кинеограф, используемый этим экземпляром (для нового кинеографа время воспроизведения сбрасывается до 0).

Результат — `` bool ``.

Категория — Sprite.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFlipbook `` | `` UPaperFlipbook* `` | — | — |

`` /Script/Paper2D.PaperFlipbookComponent:SetFlipbook ``

## `` PaperFlipbookComponent:SetLooping ``

True означает, что следует использовать зацикливание, false означает обратное.

Результат — `` void ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bNewLooping `` | `` bool `` | — | — |

`` /Script/Paper2D.PaperFlipbookComponent:SetLooping ``

## `` PaperFlipbookComponent:SetNewTime ``

Задать время нового положения воспроизведения

Результат — `` void ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewTime `` | `` float `` | — | — |

`` /Script/Paper2D.PaperFlipbookComponent:SetNewTime ``

## `` PaperFlipbookComponent:SetPlayRate ``

Задаёт новую скорость воспроизведения для этого кинеографа

Результат — `` void ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewRate `` | `` float `` | — | — |

`` /Script/Paper2D.PaperFlipbookComponent:SetPlayRate ``

## `` PaperFlipbookComponent:SetPlaybackPosition ``

Перейти на соответствующую позицию в кинеографе (в секундах). Если bFireEvents принимает значение "true", то срабатывают функции событий, в противном случае — нет.

Результат — `` void ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewPosition `` | `` float `` | — | — |
| `` bFireEvents `` | `` bool `` | — | — |

`` /Script/Paper2D.PaperFlipbookComponent:SetPlaybackPosition ``

## `` PaperFlipbookComponent:SetPlaybackPositionInFrames ``

Перейти на соответствующую позицию в кинеографе (в кадрах). Если bFireEvents принимает значение "true", то срабатывают функции событий, в противном случае — нет.

Результат — `` void ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFramePosition `` | `` int32 `` | — | — |
| `` bFireEvents `` | `` bool `` | — | — |

`` /Script/Paper2D.PaperFlipbookComponent:SetPlaybackPositionInFrames ``

## `` PaperFlipbookComponent:SetSpriteColor ``

Задать цвет спрайта

Результат — `` void ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewColor `` | `` FLinearColor `` | — | — |

`` /Script/Paper2D.PaperFlipbookComponent:SetSpriteColor ``

## `` PaperFlipbookComponent:Stop ``

Остановить воспроизведение кинеографа

Результат — `` void ``.

Категория — Components|Flipbook.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Paper2D.PaperFlipbookComponent:Stop ``

## `` PaperGroupedSpriteComponent:AddInstance ``

Добавить экземпляр в данный компонент. Преобразование может быть реализовано либо в локальном пространстве этого компонента, либо в пространстве мира.

Результат — `` int32 ``.

Категория — Components|Sprite.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Transform `` | `` FTransform `` | out, reference, const | — |
| `` Sprite `` | `` UPaperSprite* `` | — | — |
| `` bWorldSpace `` | `` bool `` | — | `` false `` |
| `` Color `` | `` FLinearColor `` | — | `` (R=1.000000,G=1.000000,B=1.000000,A=1.000000) `` |

`` /Script/Paper2D.PaperGroupedSpriteComponent:AddInstance ``

## `` PaperGroupedSpriteComponent:ClearInstances ``

Очистить все экземпляры, отрисовываемые этим компонентом

Результат — `` void ``.

Категория — Components|Sprite.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Paper2D.PaperGroupedSpriteComponent:ClearInstances ``

## `` PaperGroupedSpriteComponent:GetInstanceCount ``

Получить количество экземпляров в этом компоненте

Результат — `` int32 ``.

Категория — Components|Sprite.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Paper2D.PaperGroupedSpriteComponent:GetInstanceCount ``

## `` PaperGroupedSpriteComponent:GetInstanceTransform ``

Получить преобразование для указанного экземпляра. Экземпляр возвращается в локальное пространство этого компонента, если не задано значение bWorldSpace.  При успехе возвращает значение True.

Результат — `` bool ``.

Категория — Components|Sprite.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InstanceIndex `` | `` int32 `` | — | — |
| `` OutInstanceTransform `` | `` FTransform `` | out | — |
| `` bWorldSpace `` | `` bool `` | — | `` false `` |

`` /Script/Paper2D.PaperGroupedSpriteComponent:GetInstanceTransform ``

## `` PaperGroupedSpriteComponent:RemoveInstance ``

Удалить указанный экземпляр. При успешном выполнении возвращает значение "true".

Результат — `` bool ``.

Категория — Components|Sprite.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InstanceIndex `` | `` int32 `` | — | — |

`` /Script/Paper2D.PaperGroupedSpriteComponent:RemoveInstance ``

## `` PaperGroupedSpriteComponent:SortInstancesAlongAxis ``

Сортировать все экземпляры по их положению в мировом пространстве по указанной оси

Результат — `` void ``.

Категория — Components|Sprite.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldSpaceSortAxis `` | `` FVector `` | — | — |

`` /Script/Paper2D.PaperGroupedSpriteComponent:SortInstancesAlongAxis ``

## `` PaperGroupedSpriteComponent:UpdateInstanceColor ``

Обновить цвет для указанного экземпляра. При успешном выполнении возвращает true.

Результат — `` bool ``.

Категория — Components|Sprite.

Флаги — RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InstanceIndex `` | `` int32 `` | — | — |
| `` NewInstanceColor `` | `` FLinearColor `` | — | — |
| `` bMarkRenderStateDirty `` | `` bool `` | — | `` true `` |

`` /Script/Paper2D.PaperGroupedSpriteComponent:UpdateInstanceColor ``

## `` PaperGroupedSpriteComponent:UpdateInstanceTransform ``

Обновить преобразование для указанного экземпляра. Экземпляр задаётся в локальном пространстве данного компонента, если не задано значение bWorldSpace.  При успехе возвращает значение True.

Результат — `` bool ``.

Категория — Components|Sprite.

Флаги — RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InstanceIndex `` | `` int32 `` | — | — |
| `` NewInstanceTransform `` | `` FTransform `` | out, reference, const | — |
| `` bWorldSpace `` | `` bool `` | — | `` false `` |
| `` bMarkRenderStateDirty `` | `` bool `` | — | `` true `` |
| `` bTeleport `` | `` bool `` | — | `` false `` |

`` /Script/Paper2D.PaperGroupedSpriteComponent:UpdateInstanceTransform ``

## `` PaperSpriteBlueprintLibrary:MakeBrushFromSprite ``

В метаданных движка назначение этой функции не описано.

Результат — `` FSlateBrush ``.

Категория — Widget|Brush.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sprite `` | `` UPaperSprite* `` | — | — |
| `` Width `` | `` int32 `` | — | — |
| `` Height `` | `` int32 `` | — | — |

`` /Script/Paper2D.PaperSpriteBlueprintLibrary:MakeBrushFromSprite ``

## `` PaperSpriteComponent:GetSprite ``

Получает PaperSprite, используемый этим экземпляром.

Результат — `` UPaperSprite* ``.

Категория — Sprite.

Флаги — RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/Paper2D.PaperSpriteComponent:GetSprite ``

## `` PaperSpriteComponent:SetSprite ``

Изменить PaperSprite, используемый этим экземпляром.

Результат — `` bool ``.

Категория — Sprite.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewSprite `` | `` UPaperSprite* `` | — | — |

`` /Script/Paper2D.PaperSpriteComponent:SetSprite ``

## `` PaperSpriteComponent:SetSpriteColor ``

Задать цвет спрайта

Результат — `` void ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewColor `` | `` FLinearColor `` | — | — |

`` /Script/Paper2D.PaperSpriteComponent:SetSpriteColor ``

## `` PaperTerrainComponent:SetTerrainColor ``

Задать цвет рельефа

Результат — `` void ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewColor `` | `` FLinearColor `` | — | — |

`` /Script/Paper2D.PaperTerrainComponent:SetTerrainColor ``

## `` PaperTileMapComponent:AddNewLayer ``

Создаёт и добавляет новый слой на карту плиток.
Примечание. Работает только с компонентами, которые владеют собственной картой плиток (OwnsTileMap возвращает true), при этом нельзя изменять отдельные ресурсы карты плиток

Результат — `` UPaperTileLayer* ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Paper2D.PaperTileMapComponent:AddNewLayer ``

## `` PaperTileMapComponent:CreateNewTileMap ``

Создаёт новую карту плиток указанного размера, заменяя ссылку на TileMap (или сбрасывая предыдущую)

@param MapWidth Ширина карты (в плитках)
@param MapHeight Высота карты (в плитках)
@param TileWidth Ширина одной плитки (в пикселях)
@param TileHeight Высота одной плитки (в пикселях)
@param bCreateLayer Создавать ли пустой слой?

Результат — `` void ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MapWidth `` | `` int32 `` | — | `` 4 `` |
| `` MapHeight `` | `` int32 `` | — | `` 4 `` |
| `` TileWidth `` | `` int32 `` | — | `` 32 `` |
| `` TileHeight `` | `` int32 `` | — | `` 32 `` |
| `` PixelsPerUnrealUnit `` | `` float `` | — | `` 1.000000 `` |
| `` bCreateLayer `` | `` bool `` | — | `` true `` |

`` /Script/Paper2D.PaperTileMapComponent:CreateNewTileMap ``

## `` PaperTileMapComponent:GetLayerColor ``

Получает множитель цвета определённого слоя (умножаемый на цвет карты плиток и передаваемый материалу как цвет вершины)

Результат — `` FLinearColor ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Layer `` | `` int32 `` | — | `` 0 `` |

`` /Script/Paper2D.PaperTileMapComponent:GetLayerColor ``

## `` PaperTileMapComponent:GetMapSize ``

Возвращает размер карты плиток

Результат — `` void ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MapWidth `` | `` int32 `` | out | — |
| `` MapHeight `` | `` int32 `` | out | — |
| `` NumLayers `` | `` int32 `` | out | — |

`` /Script/Paper2D.PaperTileMapComponent:GetMapSize ``

## `` PaperTileMapComponent:GetTile ``

Возвращает содержимое указанной ячейки плитки

Результат — `` FPaperTileInfo ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` X `` | `` int32 `` | — | — |
| `` Y `` | `` int32 `` | — | — |
| `` Layer `` | `` int32 `` | — | — |

`` /Script/Paper2D.PaperTileMapComponent:GetTile ``

## `` PaperTileMapComponent:GetTileCenterPosition ``

Возвращает положение центра указанной плитки

Результат — `` FVector ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TileX `` | `` int32 `` | — | — |
| `` TileY `` | `` int32 `` | — | — |
| `` LayerIndex `` | `` int32 `` | — | `` 0 `` |
| `` bWorldSpace `` | `` bool `` | — | `` false `` |

`` /Script/Paper2D.PaperTileMapComponent:GetTileCenterPosition ``

## `` PaperTileMapComponent:GetTileCornerPosition ``

Возвращает положение левого верхнего угла указанной плитки

Результат — `` FVector ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TileX `` | `` int32 `` | — | — |
| `` TileY `` | `` int32 `` | — | — |
| `` LayerIndex `` | `` int32 `` | — | `` 0 `` |
| `` bWorldSpace `` | `` bool `` | — | `` false `` |

`` /Script/Paper2D.PaperTileMapComponent:GetTileCornerPosition ``

## `` PaperTileMapComponent:GetTileMapColor ``

Получает глобальный множитель цвета карты плиток (умножаемый на цвет слоя и передаваемый материалу как цвет вершины)

Результат — `` FLinearColor ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/Paper2D.PaperTileMapComponent:GetTileMapColor ``

## `` PaperTileMapComponent:GetTilePolygon ``

Возвращает многоугольник указанной плитки (4 или 6 вершин, в форме прямоугольника, ромба или шестиугольника)

Результат — `` void ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TileX `` | `` int32 `` | — | — |
| `` TileY `` | `` int32 `` | — | — |
| `` Points `` | `` TArray<FVector> `` | out | — |
| `` LayerIndex `` | `` int32 `` | — | `` 0 `` |
| `` bWorldSpace `` | `` bool `` | — | `` false `` |

`` /Script/Paper2D.PaperTileMapComponent:GetTilePolygon ``

## `` PaperTileMapComponent:MakeTileMapEditable ``

Делает редактируемым ресурс карты плиток, на который указывает этот компонент.  Ничего не происходит, если его экземпляр уже создан, но
если карта плиток является ссылкой на ресурс, он клонируется для создания уникального экземпляра.

Результат — `` void ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Paper2D.PaperTileMapComponent:MakeTileMapEditable ``

## `` PaperTileMapComponent:OwnsTileMap ``

Принадлежит ли этому компоненту карта плиток (является ли он экземпляром, а не ссылкой на ресурс)?

Результат — `` bool ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/Paper2D.PaperTileMapComponent:OwnsTileMap ``

## `` PaperTileMapComponent:RebuildCollision ``

Перестраивает столкновение для карты плиток

Результат — `` void ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/Paper2D.PaperTileMapComponent:RebuildCollision ``

## `` PaperTileMapComponent:ResizeMap ``

Изменяет размер карты плиток. (Примечание. Это работает только с компонентами, которые владеют собственной картой плиток (OwnsTileMap возвращает значение true), при этом нельзя изменять отдельные ресурсы карты плиток)

Результат — `` void ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewWidthInTiles `` | `` int32 `` | — | — |
| `` NewHeightInTiles `` | `` int32 `` | — | — |

`` /Script/Paper2D.PaperTileMapComponent:ResizeMap ``

## `` PaperTileMapComponent:SetDefaultCollisionThickness ``

Задаёт толщину по умолчанию для любых слоёв, которые не переопределяют толщину столкновения
Примечание: это будет работать только с компонентами, у которых есть своя собственная карта плиток (OwnsTileMap возвращает значение true); вы не можете изменять отдельные ресурсы карты плиток

Результат — `` void ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Thickness `` | `` float `` | — | — |
| `` bRebuildCollision `` | `` bool `` | — | `` true `` |

`` /Script/Paper2D.PaperTileMapComponent:SetDefaultCollisionThickness ``

## `` PaperTileMapComponent:SetLayerCollision ``

Задаёт толщину столкновения для определённого слоя
Примечание. Работает только с компонентами, которые владеют собственной картой плиток (OwnsTileMap возвращает true), при этом нельзя изменять отдельные ресурсы карты плиток

Результат — `` void ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Layer `` | `` int32 `` | — | `` 0 `` |
| `` bHasCollision `` | `` bool `` | — | `` true `` |
| `` bOverrideThickness `` | `` bool `` | — | `` true `` |
| `` CustomThickness `` | `` float `` | — | `` 50.000000 `` |
| `` bOverrideOffset `` | `` bool `` | — | `` false `` |
| `` CustomOffset `` | `` float `` | — | `` 0.000000 `` |
| `` bRebuildCollision `` | `` bool `` | — | `` true `` |

`` /Script/Paper2D.PaperTileMapComponent:SetLayerCollision ``

## `` PaperTileMapComponent:SetLayerColor ``

Задаёт множитель цвета для определённого слоя (умножаемый на цвет карты плиток и передаваемый материалу как цвет вершины)
Примечание: работает только с компонентами, которые имеют собственную карту плиток (OwnsTileMap возвращает значение "true"), при этом нельзя изменять отдельные ресурсы карты плиток

Результат — `` void ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewColor `` | `` FLinearColor `` | — | — |
| `` Layer `` | `` int32 `` | — | `` 0 `` |

`` /Script/Paper2D.PaperTileMapComponent:SetLayerColor ``

## `` PaperTileMapComponent:SetTile ``

Изменяет содержимое указанной ячейки плитки (Примечание: это будет работать только с компонентами, у которых есть своя собственная карта плиток (OwnsTileMap возвращает значение true); вы не можете изменять отдельные ресурсы карты плиток)
Примечание: не обновляет коллизию по умолчанию; при необходимости вызовите RebuildCollision после внесения всех изменений в кадр

Результат — `` void ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` X `` | `` int32 `` | — | — |
| `` Y `` | `` int32 `` | — | — |
| `` Layer `` | `` int32 `` | — | — |
| `` NewValue `` | `` FPaperTileInfo `` | — | — |

`` /Script/Paper2D.PaperTileMapComponent:SetTile ``

## `` PaperTileMapComponent:SetTileMap ``

Изменить PaperTileMap, используемый этим экземпляром.

Результат — `` bool ``.

Категория — Sprite.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewTileMap `` | `` UPaperTileMap* `` | — | — |

`` /Script/Paper2D.PaperTileMapComponent:SetTileMap ``

## `` PaperTileMapComponent:SetTileMapColor ``

Задаёт глобальный множитель цвета карты плиток (умножаемый на цвет слоя и передаваемый материалу как цвет вершины)

Результат — `` void ``.

Категория — Sprite.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewColor `` | `` FLinearColor `` | — | — |

`` /Script/Paper2D.PaperTileMapComponent:SetTileMapColor ``

## `` TileMapBlueprintLibrary:BreakTile ``

Разбивает информацию для плитки

Результат — `` void ``.

Категория — Sprite.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Tile `` | `` FPaperTileInfo `` | — | — |
| `` TileIndex `` | `` int32 `` | out | — |
| `` TileSet `` | `` UPaperTileSet* `` | out | — |
| `` bFlipH `` | `` bool `` | out | — |
| `` bFlipV `` | `` bool `` | out | — |
| `` bFlipD `` | `` bool `` | out | — |

`` /Script/Paper2D.TileMapBlueprintLibrary:BreakTile ``

## `` TileMapBlueprintLibrary:GetTileTransform ``

Возвращает преобразование для плитки

Результат — `` FTransform ``.

Категория — Sprite.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Tile `` | `` FPaperTileInfo `` | — | — |

`` /Script/Paper2D.TileMapBlueprintLibrary:GetTileTransform ``

## `` TileMapBlueprintLibrary:GetTileUserData ``

Возвращает имя данных пользователя для указанной плитки, или NAME_None, если указанные пользователем данные отсутствуют

Результат — `` FName ``.

Категория — Sprite.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Tile `` | `` FPaperTileInfo `` | — | — |

`` /Script/Paper2D.TileMapBlueprintLibrary:GetTileUserData ``

## `` TileMapBlueprintLibrary:MakeTile ``

Создаёт плитку на основе указанной информации

Результат — `` FPaperTileInfo ``.

Категория — Sprite.

Флаги — Final, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TileIndex `` | `` int32 `` | — | — |
| `` TileSet `` | `` UPaperTileSet* `` | — | — |
| `` bFlipH `` | `` bool `` | — | — |
| `` bFlipV `` | `` bool `` | — | — |
| `` bFlipD `` | `` bool `` | — | — |

`` /Script/Paper2D.TileMapBlueprintLibrary:MakeTile ``

