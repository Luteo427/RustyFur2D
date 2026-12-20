# VirtualCamera

[Все модули](README.md)

## `` AssetFilteringAndSortingFunctionLibrary:GetAllAssetsByMetaDataTags ``

Получает все ресурсы с заданными тегами.

`` /Script/VirtualCamera.AssetFilteringAndSortingFunctionLibrary:GetAllAssetsByMetaDataTags ``

## `` GameViewFunctionLibrary:CanToggleGameView ``

@return Можем мы переключать игровое представление или нет.
@note Работает только в сборках редактора.

`` /Script/VirtualCamera.GameViewFunctionLibrary:CanToggleGameView ``

## `` GameViewFunctionLibrary:IsInGameView ``

@return Включено ли в настоящий момент игровое представление.
@note Работает только в сборках редактора.

`` /Script/VirtualCamera.GameViewFunctionLibrary:IsInGameView ``

## `` GameViewFunctionLibrary:RestoreGameViewStates ``

Задаёт игровое представление в окнах просмотра в соответствии с картой. Утилита, предназначенная для использования вместе с SnapshotGameViewStates.
@note Работает только в сборках редактора.

`` /Script/VirtualCamera.GameViewFunctionLibrary:RestoreGameViewStates ``

## `` GameViewFunctionLibrary:SetGameViewEnabled ``

Указывает, должно ли быть включено игровое представление в указанном окне просмотра.
@note Работает только в сборках редактора.

`` /Script/VirtualCamera.GameViewFunctionLibrary:SetGameViewEnabled ``

## `` GameViewFunctionLibrary:SetGameViewEnabledForAllViewports ``

Задаёт игровое представление для всех открытых окон просмотра.
@note Работает только в сборках редактора.

`` /Script/VirtualCamera.GameViewFunctionLibrary:SetGameViewEnabledForAllViewports ``

## `` GameViewFunctionLibrary:SnapshotGameViewStates ``

@return Возвращает состояние каждого окна просмотра. Возвращённая карта не будет содержать записей об окнах просмотра, которые в настоящий момент не открыты.
@note Работает только в сборках редактора.

`` /Script/VirtualCamera.GameViewFunctionLibrary:SnapshotGameViewStates ``

## `` GameViewFunctionLibrary:ToggleGameView ``

Включает/выключает игровое представление.
В игровом представлении сцена показывается так, как она будет выглядеть в игре.

@note Работает только в сборках редактора.

`` /Script/VirtualCamera.GameViewFunctionLibrary:ToggleGameView ``

## `` LevelSequenceVCamLibrary:ClearVCamConstraintBakeTracks ``

Удаляет прописанные ключи преобразования, которые конфликтуют с ограничением родительского элемента при привязке VCam.
Устанавливает TransformMask секции в соответствии с TransformFilter ограничения,
чтобы оценивались только ограниченные оси. Вызвать ещё раз, если TransformFilter изменится.

@param Sequence    Видеоряд для операции.
@param VCamActor   Актор VCam для очистки. Передать nullptr для обработки всех привязок с каналами ограничений.
@return Возвращает количество очищенных секций.

`` /Script/VirtualCamera.LevelSequenceVCamLibrary:ClearVCamConstraintBakeTracks ``

## `` LevelSequenceVCamLibrary:FindPilotableCamerasInActiveLevelSequence ``

Получает все камеры, созданные на данный момент активным видеорядом.
Примечание: нужно было вызвать ULevelSequenceEditorBlueprintLibrary::OpenLevelSequence перед вызовом этой функции.
Примечание: работает только в редакторе.

`` /Script/VirtualCamera.LevelSequenceVCamLibrary:FindPilotableCamerasInActiveLevelSequence ``

## `` LevelSequenceVCamLibrary:HasAnyCameraCutsInLevelSequence ``

Проверяет, настроены ли для этой последовательности какие-либо быстрые переключения камеры.

Если да, то для управления последовательностью в режиме полёта следует использовать ULevelSequenceEditorBlueprintLibrary::SetLockCameraCutToViewport вместо непосредственного управления в режиме полёта
с помощью FindLevelSequencePilotableCamerasInActiveLevelSequence.

`` /Script/VirtualCamera.LevelSequenceVCamLibrary:HasAnyCameraCutsInLevelSequence ``

## `` MultiUserTakesVCamFunctionLibrary:GetRecordOnClient ``

Получает значение флажка в столбце "Запись на клиент" в настройках в нижней части вкладки "Регистратор дублей".
Эта функция запрашивает состояние любых подключённых клиентов. В случае локального клиента вы также можете использовать GetRecordOnClientLocal.

@param ClientEndpointId Идентификатор клиента. Получить можно, например, с помощью UMultiUserSubsystem::GetRemoteClientIds или UMultiUserSubsystem::GetLocalClientId.

`` /Script/VirtualCamera.MultiUserTakesVCamFunctionLibrary:GetRecordOnClient ``

## `` MultiUserTakesVCamFunctionLibrary:GetRecordOnClientLocal ``

Получает значение флажка в столбце "Запись на клиент" в настройках в нижней части вкладки "Регистратор дублей".
Это утилита для получения значения локального клиента; также можно использовать GetRecordOnClient.

`` /Script/VirtualCamera.MultiUserTakesVCamFunctionLibrary:GetRecordOnClientLocal ``

## `` MultiUserTakesVCamFunctionLibrary:GetSynchronizeTakeRecorderTransactions ``

Получает значение флажка SynchronizeTakeRecorderTransactions в настройках в нижней части вкладки "Регистратор дублей".
Эта функция запрашивает состояние любых подключённых клиентов. Для локального клиента вы также можете использовать GetSynchronizeTakeRecorderTransactionsLocal.

@param ClientEndpointId Идентификатор клиента. Получить можно, например, с помощью UMultiUserSubsystem::GetRemoteClientIds или UMultiUserSubsystem::GetLocalClientId.

`` /Script/VirtualCamera.MultiUserTakesVCamFunctionLibrary:GetSynchronizeTakeRecorderTransactions ``

## `` MultiUserTakesVCamFunctionLibrary:GetSynchronizeTakeRecorderTransactionsLocal ``

Получает значение флажка SynchronizeTakeRecorderTransactions в настройках в нижней части вкладки "Регистратор дублей".
Это утилита для получения значения локального клиента; также можно использовать GetSynchronizeTakeRecorderTransactions.

`` /Script/VirtualCamera.MultiUserTakesVCamFunctionLibrary:GetSynchronizeTakeRecorderTransactionsLocal ``

## `` MultiUserTakesVCamFunctionLibrary:SetRecordOnClient ``

Устанавливает значение флажка в столбце "Запись на клиент" в настройках в нижней части вкладки "Регистратор дублей".
Эта функция запрашивает состояние любых подключённых клиентов. Применительно к локальному клиенту вы также можете использовать SetRecordOnClientLocal.

@param ClientEndpointId Идентификатор клиента. Получить можно, например, с помощью UMultiUserSubsystem::GetRemoteClientIds или UMultiUserSubsystem::GetLocalClientId.
@param bNewValue Новое задаваемое значение.

`` /Script/VirtualCamera.MultiUserTakesVCamFunctionLibrary:SetRecordOnClient ``

## `` MultiUserTakesVCamFunctionLibrary:SetRecordOnClientLocal ``

Устанавливает значение флажка в столбце "Запись на клиент" в настройках в нижней части вкладки "Регистратор дублей".
Это утилита для задания значения локального клиента; также можно использовать SetRecordOnClient.

`` /Script/VirtualCamera.MultiUserTakesVCamFunctionLibrary:SetRecordOnClientLocal ``

## `` MultiUserTakesVCamFunctionLibrary:SetSynchronizeTakeRecorderTransactionsLocal ``

Задаёт значение флажка SynchronizeTakeRecorderTransactions в настройках в нижней части вкладки "Регистратор дублей".
@note Можно задавать только значение локального клиента. Выполнение настроек на удалённых клиентах не реализовано (технических сложностей нет, просто в этом никогда не возникала необходимость).

`` /Script/VirtualCamera.MultiUserTakesVCamFunctionLibrary:SetSynchronizeTakeRecorderTransactionsLocal ``

## `` TakeMetaDataTagsFunctionLibrary:GetAllTakeMetaDataTags ``

Получает все теги для TakeMetaData

`` /Script/VirtualCamera.TakeMetaDataTagsFunctionLibrary:GetAllTakeMetaDataTags ``

## `` TakeMetaDataTagsFunctionLibrary:GetTakeMetaDataTag_Description ``

Тег реестра ресурсов, содержащий описание пользователя для этих метаданных

`` /Script/VirtualCamera.TakeMetaDataTagsFunctionLibrary:GetTakeMetaDataTag_Description ``

## `` TakeMetaDataTagsFunctionLibrary:GetTakeMetaDataTag_LevelPath ``

Тег реестра ресурсов, содержащий путь уровня для этих метаданных

`` /Script/VirtualCamera.TakeMetaDataTagsFunctionLibrary:GetTakeMetaDataTag_LevelPath ``

## `` TakeMetaDataTagsFunctionLibrary:GetTakeMetaDataTag_Slate ``

Тег реестра ресурсов, содержащий планшет для этих метаданных

`` /Script/VirtualCamera.TakeMetaDataTagsFunctionLibrary:GetTakeMetaDataTag_Slate ``

## `` TakeMetaDataTagsFunctionLibrary:GetTakeMetaDataTag_TakeNumber ``

Тег реестра ресурсов, содержащий номер дубля для этих метаданных

`` /Script/VirtualCamera.TakeMetaDataTagsFunctionLibrary:GetTakeMetaDataTag_TakeNumber ``

## `` TakeMetaDataTagsFunctionLibrary:GetTakeMetaDataTag_TimecodeIn ``

Тег реестра ресурсов, содержащий временной код входа для этих метаданных

`` /Script/VirtualCamera.TakeMetaDataTagsFunctionLibrary:GetTakeMetaDataTag_TimecodeIn ``

## `` TakeMetaDataTagsFunctionLibrary:GetTakeMetaDataTag_TimecodeOut ``

Тег реестра ресурсов, содержащий временной код выхода для этих метаданных

`` /Script/VirtualCamera.TakeMetaDataTagsFunctionLibrary:GetTakeMetaDataTag_TimecodeOut ``

## `` TakeMetaDataTagsFunctionLibrary:GetTakeMetaDataTag_Timestamp ``

Тег реестра ресурсов, содержащий метку времени для этих метаданных

`` /Script/VirtualCamera.TakeMetaDataTagsFunctionLibrary:GetTakeMetaDataTag_Timestamp ``

## `` VCamBlueprintFunctionLibrary:CalculateAutoFocusDistance ``

Вычисляет автофокус

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:CalculateAutoFocusDistance ``

## `` VCamBlueprintFunctionLibrary:CallFunctionByName ``

Возвращает значение true, если поза была обнаружена и правильно выполнена.

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:CallFunctionByName ``

## `` VCamBlueprintFunctionLibrary:ClearCameraOverscan ``

Удаляет переполнение с камеры

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:ClearCameraOverscan ``

## `` VCamBlueprintFunctionLibrary:ConvertStringToFrameRate ``

Преобразует двойную частоту кадров в FFrameRate

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:ConvertStringToFrameRate ``

## `` VCamBlueprintFunctionLibrary:CopyToCineCameraActor ``

Копирует все свойства из CineCameraComponent в CineCameraActor и обеспечивает обновление корневого преобразования актора, чтобы компоненты CameraComponents оказались в том же положении в пространстве мира

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:CopyToCineCameraActor ``

## `` VCamBlueprintFunctionLibrary:DeprojectScreenToWorld ``

Преобразование положения в двумерном пространстве экрана в положение и направление в трёхмерном пространстве мира в активном окне просмотра. Возвращает false, если не удаётся определить значение.

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:DeprojectScreenToWorld ``

## `` VCamBlueprintFunctionLibrary:DeprojectScreenToWorldByViewport ``

Преобразует положения в двумерном пространстве экрана в положение и направление в трёхмерном пространстве мира в указанном окне просмотра. Возвращает false, если не удаётся определить значение. Работает только в сборках редактора.

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:DeprojectScreenToWorldByViewport ``

## `` VCamBlueprintFunctionLibrary:EditorLoadAsset ``

Загрузить ресурс через путь.

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:EditorLoadAsset ``

## `` VCamBlueprintFunctionLibrary:EditorSaveAsset ``

Сохранить ресурс через путь. При успешном выполнении возвращает true.

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:EditorSaveAsset ``

## `` VCamBlueprintFunctionLibrary:EditorSetGameView ``

Устанавливает текущий вид игры

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:EditorSetGameView ``

## `` VCamBlueprintFunctionLibrary:EnableDebugFocusPlane ``

Включить/отключить плоскость фокуса отладки

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:EnableDebugFocusPlane ``

## `` VCamBlueprintFunctionLibrary:GetBoundObjects ``

Получить UObject привязок объекта камеры

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:GetBoundObjects ``

## `` VCamBlueprintFunctionLibrary:GetCurrentLevelSequence ``

Получить открытый в данный момент ресурс видеоряда
@see ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:GetCurrentLevelSequence ``

## `` VCamBlueprintFunctionLibrary:GetCurrentLevelSequenceCurrentFrame ``

Получить текущее положение воспроизведения в кадрах

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:GetCurrentLevelSequenceCurrentFrame ``

## `` VCamBlueprintFunctionLibrary:GetDisplayRate ``

Взять частоту отображения из MovieScene в LevelSequences

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:GetDisplayRate ``

## `` VCamBlueprintFunctionLibrary:GetLevelSequenceFrameAsTimecode ``

Конвертировать кадр из видеоряда во временной код

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:GetLevelSequenceFrameAsTimecode ``

## `` VCamBlueprintFunctionLibrary:GetLevelSequenceFrameAsTimecodeWithoutObject ``

Конвертировать кадр из видеоряда во временной код, используя только заданную частоту отображения

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:GetLevelSequenceFrameAsTimecodeWithoutObject ``

## `` VCamBlueprintFunctionLibrary:GetLevelSequenceLengthInFrames ``

Получить длительность видеоряда в кадрах

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:GetLevelSequenceLengthInFrames ``

## `` VCamBlueprintFunctionLibrary:GetNextUndoDescription ``

Возвращает описание действия отмены, которое будет выполнено следующим.

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:GetNextUndoDescription ``

## `` VCamBlueprintFunctionLibrary:GetObjectMetadataTags ``

Получает теги метаданных UObject

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:GetObjectMetadataTags ``

## `` VCamBlueprintFunctionLibrary:GetPendingTakeLevelSequence ``

Получает видеоряд, связанный с текущим ожидающим дублем.
@see См. ITakeRecorderModule::GetPendingTake

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:GetPendingTakeLevelSequence ``

## `` VCamBlueprintFunctionLibrary:GetPlaybackSpeed ``

Получить скорость воспроизведения в Sequencer

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:GetPlaybackSpeed ``

## `` VCamBlueprintFunctionLibrary:ImportSnapshotTexture ``

Импортирует изображение как uasset

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:ImportSnapshotTexture ``

## `` VCamBlueprintFunctionLibrary:IsAssetDirty ``

Проверяет, сохранён ресурс или нет

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:IsAssetDirty ``

## `` VCamBlueprintFunctionLibrary:IsCurrentLevelSequencePlaying ``

Проверить активность воспроизведения последовательности.

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:IsCurrentLevelSequencePlaying ``

## `` VCamBlueprintFunctionLibrary:IsGameRunning ``

Возвращает значение true, если не в редакторе или при запуске игры в режиме игры в редакторе или симуляции

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:IsGameRunning ``

## `` VCamBlueprintFunctionLibrary:IsRecording ``

Проверить активность записи

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:IsRecording ``

## `` VCamBlueprintFunctionLibrary:ModifyObjectMetadataTags ``

Изменяет теги метаданных UObject, добавляя тег, если он не существует.

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:ModifyObjectMetadataTags ``

## `` VCamBlueprintFunctionLibrary:MultiTraceHitProxyOnViewport ``

Трассирует из окна просмотра и возвращает все компоненты, влияющие на пиксели, окружающие InScreenPosition.
Размер проверяемой области пикселей регулируется InQueryParams.HitProxySize.

Находит акторов, у которых установлен NoCollision. Актор находится путём определения акторов, воздействующих на указанный пиксель.
Эта функция предназначена для сборок редактора; в сборках среды выполнения она возвращает false.

@param InScreenPosition Положение окна просмотра для трассировки
@param InTargetViewport Окно просмотра для трассировки
@param InQueryParams Параметры запроса акторов
@param Result Результат, задаётся, если эта функция возвращает true.

@return Была ли запись произведена в Result

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:MultiTraceHitProxyOnViewport ``

## `` VCamBlueprintFunctionLibrary:OpenLevelSequence ``

Открыть ресурс видеоряда

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:OpenLevelSequence ``

## `` VCamBlueprintFunctionLibrary:PauseCurrentLevelSequence ``

Приостановить текущий видеоряд

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:PauseCurrentLevelSequence ``

## `` VCamBlueprintFunctionLibrary:PilotActor ``

Управление предоставленным актором с использованием редактирования с помощью сценариев

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:PilotActor ``

## `` VCamBlueprintFunctionLibrary:PlayCurrentLevelSequence ``

Воспроизвести текущий видеоряд

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:PlayCurrentLevelSequence ``

## `` VCamBlueprintFunctionLibrary:SetCameraOverscan ``

Добавляет камере асимметричное переполнение.

@param InCameraComponent Камера, которой добавляется переполнение
@param InAsymmetricOverscan Величина применяемого асимметричного переполнения: от 0,0 (без переполнения) до 1,0 (переполнение 100%). По определению,
                                                             X — левый край экрана, Y — правый край экрана, Z — верхний край экрана, а W — нижний край экрана.     @param bScaleResolution Показывает, следует ли масштабировать разрешение, чтобы для исходной пирамиды видимости камеры сохранялось то же разрешение.

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:SetCameraOverscan ``

## `` VCamBlueprintFunctionLibrary:SetCurrentLevelSequenceCurrentFrame ``

Установить положение воспроизведения для текущего видеоряда в кадрах

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:SetCurrentLevelSequenceCurrentFrame ``

## `` VCamBlueprintFunctionLibrary:SetOnTakeRecorderSlateChanged ``

Вызывается при изменении состояния.

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:SetOnTakeRecorderSlateChanged ``

## `` VCamBlueprintFunctionLibrary:SetPlaybackSpeed ``

Установить скорость воспроизведения в Sequencer

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:SetPlaybackSpeed ``

## `` VCamBlueprintFunctionLibrary:SortAssetsByTimecodeAssetData ``

Сортировать массив FAssetData по временному коду метаданных *

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:SortAssetsByTimecodeAssetData ``

## `` VCamBlueprintFunctionLibrary:TimecodeToFrameAmount ``

Преобразовать временной код в количество кадров с заданной частотой кадров

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:TimecodeToFrameAmount ``

## `` VCamBlueprintFunctionLibrary:UpdatePostProcessSettingsForCapture ``

Обновляет PostProcessingSettings предоставленного компонента USceneCaptureComponent2D. При успешном выполнении возвращает значение true.

`` /Script/VirtualCamera.VCamBlueprintFunctionLibrary:UpdatePostProcessSettingsForCapture ``

## `` VCamTakesMetaDataMigration:GetFavoriteLevel ``

Получает рейтинг избранного. Рейтинг избранного отображается в виде количества звёзд, обычно от 1 до 3, если оценка выставлена.
Перенос не выполняется. Сначала ищет новый источник данных, и при его отсутствии возвращается к устаревшим данным.
@return Возвращает информацию том, хранятся какие-либо данные (старые или новые) или нет.

`` /Script/VirtualCamera.VCamTakesMetaDataMigration:GetFavoriteLevel ``

## `` VCamTakesMetaDataMigration:GetFavoriteLevelByAssetData ``

Получает рейтинг избранного. Рейтинг избранного отображается в виде количества звёзд, обычно от 1 до 3, если оценка выставлена.
Перенос не выполняется. Сначала ищет новый источник данных, и при его отсутствии возвращается к устаревшим данным.
@return Возвращает информацию том, хранятся какие-либо данные (старые или новые) или нет.

`` /Script/VirtualCamera.VCamTakesMetaDataMigration:GetFavoriteLevelByAssetData ``

## `` VCamTakesMetaDataMigration:GetIsFlagged ``

Получает информацию о том, было это отмечено пользователем или нет.
Перенос не выполняется. Сначала ищет новый источник данных, и при его отсутствии возвращается к устаревшим данным.
@return Возвращает информацию том, хранятся какие-либо данные (старые или новые) или нет.

`` /Script/VirtualCamera.VCamTakesMetaDataMigration:GetIsFlagged ``

## `` VCamTakesMetaDataMigration:GetIsFlaggedByAssetData ``

Получает информацию о том, было это отмечено пользователем или нет.
Перенос не выполняется. Сначала ищет новый источник данных, и при его отсутствии возвращается к устаревшим данным.
@return Возвращает информацию том, хранятся какие-либо данные (старые или новые) или нет.

`` /Script/VirtualCamera.VCamTakesMetaDataMigration:GetIsFlaggedByAssetData ``

## `` VCamTakesMetaDataMigration:GetIsNoGood ``

Получает информацию о том, отметил или нет пользователь этот дубль как неудачный.
Перенос не выполняется. Сначала ищет новый источник данных, и при его отсутствии возвращается к устаревшим данным.
@return Возвращает информацию том, хранятся какие-либо данные (старые или новые) или нет.

`` /Script/VirtualCamera.VCamTakesMetaDataMigration:GetIsNoGood ``

## `` VCamTakesMetaDataMigration:GetIsNoGoodByAssetData ``

Получает информацию о том, отметил или нет пользователь этот дубль как неудачный.
Перенос не выполняется. Сначала ищет новый источник данных, и при его отсутствии возвращается к устаревшим данным.
@return Возвращает информацию том, хранятся какие-либо данные (старые или новые) или нет.

`` /Script/VirtualCamera.VCamTakesMetaDataMigration:GetIsNoGoodByAssetData ``

## `` VCamTakesMetaDataMigration:MigrateVCamTakesMetaData ``

Переносит UVirtualCameraClipsMetaData в UMovieSceneShotMetaData.

`` /Script/VirtualCamera.VCamTakesMetaDataMigration:MigrateVCamTakesMetaData ``

## `` VCamTakesMetaDataMigration:NeedsToMigrateVCamMetaData ``

@return Содержит или нет переданный видеоряд устаревший параметр UVirtualCameraClipsMetaData

`` /Script/VirtualCamera.VCamTakesMetaDataMigration:NeedsToMigrateVCamMetaData ``

## `` VCamTakesMetaDataMigration:NeedsToMigrateVCamMetaDataByAssetData ``

@return Содержит или нет переданный видеоряд устаревший параметр UVirtualCameraClipsMetaData

`` /Script/VirtualCamera.VCamTakesMetaDataMigration:NeedsToMigrateVCamMetaDataByAssetData ``

## `` VCamTakesMetaDataMigration:SetFavoriteLevel ``

Задаёт рейтинг избранного. Рейтинг избранного отображается в виде количества звёзд, обычно от 1 до 3, если оценка выставлена. Всегда записывает данные в новый источник данных.

`` /Script/VirtualCamera.VCamTakesMetaDataMigration:SetFavoriteLevel ``

## `` VCamTakesMetaDataMigration:SetIsFlagged ``

Указывает, было или нет это отмечено пользователем. Всегда записывает данные в новый источник данных.

`` /Script/VirtualCamera.VCamTakesMetaDataMigration:SetIsFlagged ``

## `` VCamTakesMetaDataMigration:SetIsNoGood ``

Указывает, отметил или нет пользователь этот дубль как неудачный. Всегда записывает данные в новый источник данных.

`` /Script/VirtualCamera.VCamTakesMetaDataMigration:SetIsNoGood ``

## `` VirtualCameraClipsMetaData:GetAllClipsMetaDataTags ``

Получает все теги реестра ресурсов

`` /Script/VirtualCamera.VirtualCameraClipsMetaData:GetAllClipsMetaDataTags ``

## `` VirtualCameraClipsMetaData:GetClipsMetaDataTag_PostSmoothLevel ``

Тег реестра ресурсов, содержащий уровень сглаживания после обработки

`` /Script/VirtualCamera.VirtualCameraClipsMetaData:GetClipsMetaDataTag_PostSmoothLevel ``

## `` VirtualCameraUserSettings:IsTutorialCompleted ``

@return Завершено ли обучение работе с VCam.

`` /Script/VirtualCamera.VirtualCameraUserSettings:IsTutorialCompleted ``

## `` VirtualCameraUserSettings:SetTutorialCompletionState ``

Задаёт состояние завершения обучения и сохраняет его в файл конфигурации в случае изменения.

`` /Script/VirtualCamera.VirtualCameraUserSettings:SetTutorialCompletionState ``

