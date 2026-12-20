# LevelSnapshotsEditor

[Все модули](README.md)

## `` LevelSnapshotsEditorFunctionLibrary:GenerateThumbnailForSnapshotAsset ``

Если снимок состояния сохранён в реестре, делается снимок состояния для сцены редактора и устанавливается в качестве миниатюры для снимка.

`` /Script/LevelSnapshotsEditor.LevelSnapshotsEditorFunctionLibrary:GenerateThumbnailForSnapshotAsset ``

## `` LevelSnapshotsEditorFunctionLibrary:TakeAndSaveLevelSnapshotEditorWorld ``

Использует TakeLevelSnapshotAndSaveToDisk() предполагает использование в мире в редакторе

`` /Script/LevelSnapshotsEditor.LevelSnapshotsEditorFunctionLibrary:TakeAndSaveLevelSnapshotEditorWorld ``

## `` LevelSnapshotsEditorFunctionLibrary:TakeLevelSnapshotAndSaveToDisk ``

@brief Создаёт новый ресурс снимка состояния уровня в Каталоге ресурсов и захватывает целевой мир
@param WorldContextObject Контекстный объект для выбора мира, в котором делается снимок состояния
@param FileName Желаемое имя файла ресурса
@param FolderPath Желаемое местоположение ресурса
@param bShouldCreateUniqueFileName Если true, к названию ресурса будет постепенно добавляться номер, если ресурс с похожим названием уже существует. Если false, существующий ресурс будет перезаписан новым.

`` /Script/LevelSnapshotsEditor.LevelSnapshotsEditorFunctionLibrary:TakeLevelSnapshotAndSaveToDisk ``

