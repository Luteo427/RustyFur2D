# MovieRenderPipelineEditor

[Все модули](README.md)

## `` MovieGraphQuickRenderSubsystem:BeginQuickRender ``

Начинает быструю отрисовку с использованием заданного режима и настроек.

`` /Script/MovieRenderPipelineEditor.MovieGraphQuickRenderSubsystem:BeginQuickRender ``

## `` MovieGraphQuickRenderSubsystem:CanPlayLastRender ``

Определяет, можно или нет воспроизвести последнюю отрисовку (т. е. была ли выполнена отрисовка в текущем сеансе редактора).

`` /Script/MovieRenderPipelineEditor.MovieGraphQuickRenderSubsystem:CanPlayLastRender ``

## `` MovieGraphQuickRenderSubsystem:OpenOutputDirectory ``

Открывает выходной каталог, в котором будет сохраняться медиа при быстрой отрисовке. Источником является граф, который используется для отрисовки, поэтому необходиму
указать настройки.

`` /Script/MovieRenderPipelineEditor.MovieGraphQuickRenderSubsystem:OpenOutputDirectory ``

## `` MovieGraphQuickRenderSubsystem:PlayLastRender ``

Воспроизводит последнюю отрисовку, созданную инструментом быстрой отрисовки, с использованием настроек, указанных в настройках редактора. Если в этом сеансе редактора
не было создано отрисовки, функция ничего не делает.

`` /Script/MovieRenderPipelineEditor.MovieGraphQuickRenderSubsystem:PlayLastRender ``

## `` MoviePipelineEditorBlueprintLibrary:ApplyDefaultConfigurationTypeToJob ``

Применяет пользовательский тип конфигурации по умолчанию к указанной задаче.

`` /Script/MovieRenderPipelineEditor.MoviePipelineEditorBlueprintLibrary:ApplyDefaultConfigurationTypeToJob ``

## `` MoviePipelineEditorBlueprintLibrary:AssignDefaultGraphPresetToJob ``

Назначает конфигурацию графа проекта по умолчанию для указанной задачи и переключает её в режим конфигурации графа.

`` /Script/MovieRenderPipelineEditor.MoviePipelineEditorBlueprintLibrary:AssignDefaultGraphPresetToJob ``

## `` MoviePipelineEditorBlueprintLibrary:ConvertManifestFileToString ``

Загружает указанный файл манифеста и преобразует его в FString для включения в запросы HTTP REST. Использовать в сочетании с SaveQueueToManifestFile.

`` /Script/MovieRenderPipelineEditor.MoviePipelineEditorBlueprintLibrary:ConvertManifestFileToString ``

## `` MoviePipelineEditorBlueprintLibrary:CreateJobFromSequence ``

Создание задания из порядка воспроизведения уровня. Устанавливает карту как текущий редактор мира, автор, последовательность и название задания как название последовательности для нового задания. Возвращает вновь созданное задание.

`` /Script/MovieRenderPipelineEditor.MoviePipelineEditorBlueprintLibrary:CreateJobFromSequence ``

## `` MoviePipelineEditorBlueprintLibrary:EnsureJobHasDefaultSettings ``

Убедитесь, что задача содержит добавленные настройки, указанные в настройках проекта. Операция идемпотентна для каждой задачи:
после того как настройки по умолчанию были применены,
последующие вызовы не выполняют действий, чтобы настройки, которые пользователь удалил намеренно, не восстанавливались. Передайте bForce=true для повторного применения после явного
сброса конфигурации (например, вызова SetConfiguration со свежей пустой конфигурацией).

`` /Script/MovieRenderPipelineEditor.MoviePipelineEditorBlueprintLibrary:EnsureJobHasDefaultSettings ``

## `` MoviePipelineEditorBlueprintLibrary:GetDisplayOutputPathFromJob ``

Возвращает отображаемую строку для выходного каталога в этой задаче. Не разрешает полный путь от токенов.

`` /Script/MovieRenderPipelineEditor.MoviePipelineEditorBlueprintLibrary:GetDisplayOutputPathFromJob ``

## `` MoviePipelineEditorBlueprintLibrary:IsMapValidForRemoteRender ``

Проверяет наличие в каком-либо из заданий карт, которые не смогут быть отрисованы на отдалённом расстоянии (к примеру: несохранённых карт)

`` /Script/MovieRenderPipelineEditor.MoviePipelineEditorBlueprintLibrary:IsMapValidForRemoteRender ``

## `` MoviePipelineEditorBlueprintLibrary:ResolveOutputDirectoryFromJob ``

Преобразует путь к выходному каталогу для этой задачи в максимально готовый к использованию вид, насколько это возможно. Не может
разрешить ничего, что зависит от названия эпизода, номеров кадров и т. д. В случае ошибки возвращает пустую строку.
См. TryResolveOutputDirectoryFromJob() — аналогичную функцию, которая также возвращает причину ошибки.

`` /Script/MovieRenderPipelineEditor.MoviePipelineEditorBlueprintLibrary:ResolveOutputDirectoryFromJob ``

## `` MoviePipelineEditorBlueprintLibrary:SaveBasicConfigAsGraphConfig ``

Создаёт UMovieGraphConfig из базовой конфигурации задания.
Предлагает пользователю выбрать место сохранения в диалоговом окне "Сохранить ресурс", сохраняет ресурс на диск, затем переключает
задание в режим конфигурации графа, используя только что сохранённый ресурс.

@param InJob  Задание для преобразования. Должен использоваться режим базовой конфигурации.
@return True, если граф сохранён и задание переключено; false, если задание не находится в базовом режиме,
        создание графа или ресурса не состоялось, пользователь отменил операцию или сохранение не состоялось.

`` /Script/MovieRenderPipelineEditor.MoviePipelineEditorBlueprintLibrary:SaveBasicConfigAsGraphConfig ``

## `` MoviePipelineEditorBlueprintLibrary:SaveQueueToManifestFile ``

Выберите нужную очередь, скопируйте и запишите её на диск в следующую папку: ../Saved/MovieRenderPipeline/. Возвращает скопированную очередь.

`` /Script/MovieRenderPipelineEditor.MoviePipelineEditorBlueprintLibrary:SaveQueueToManifestFile ``

## `` MoviePipelineEditorBlueprintLibrary:TryResolveOutputDirectoryFromJob ``

То же, что и ResolveOutputDirectoryFromJob: возвращает разрешённый путь к выходному каталогу, но передаёт строку ошибки через параметр
OutError, если разрешение не удалось (например, если не удалось выполнить обход графа). В случае ошибки возвращает пустую строку.

`` /Script/MovieRenderPipelineEditor.MoviePipelineEditorBlueprintLibrary:TryResolveOutputDirectoryFromJob ``

## `` MoviePipelineEditorBlueprintLibrary:WarnUserOfUnsavedMap ``

Вывести диалоговое окно, сообщающее о невозможности выполнить отрисовку из-за несохраненной карты. Отображается только кнопка OK.

`` /Script/MovieRenderPipelineEditor.MoviePipelineEditorBlueprintLibrary:WarnUserOfUnsavedMap ``

## `` MoviePipelinePIEExecutor:IsRenderingOffscreen ``

Будет ли выполнена отрисовка без появления каких-либо элементов пользовательского интерфейса (например, окна с индикацией хода отрисовки)?

`` /Script/MovieRenderPipelineEditor.MoviePipelinePIEExecutor:IsRenderingOffscreen ``

## `` MoviePipelinePIEExecutor:SetAllowUsingUnsavedLevels ``

Указывает, разрешено ли исполнителю использовать несохранённые уровни при отрисовке (по по умолчанию не разрешено). Есть ряд очень
специфических обстоятельств, когда это допустимо. Использовать только в случае уверенности, что такое разрешение не вызовет проблем.

`` /Script/MovieRenderPipelineEditor.MoviePipelinePIEExecutor:SetAllowUsingUnsavedLevels ``

## `` MoviePipelinePIEExecutor:SetIsRenderingOffscreen ``

Должна ли отрисовка выполняться без появления каких-либо элементов пользовательского интерфейса (например, окна с индикацией хода отрисовки)?

`` /Script/MovieRenderPipelineEditor.MoviePipelinePIEExecutor:SetIsRenderingOffscreen ``

## `` MoviePipelineQueueSubsystem:GetActiveExecutor ``

Возвращает активного исполнителя (если он есть). Это можно использовать для подписки на события уже выполняемой отрисовки. Может иметь значение null.

`` /Script/MovieRenderPipelineEditor.MoviePipelineQueueSubsystem:GetActiveExecutor ``

## `` MoviePipelineQueueSubsystem:GetQueue ``

Возвращает очередь конвейеров видеоролика, которые требуют отрисовки.

`` /Script/MovieRenderPipelineEditor.MoviePipelineQueueSubsystem:GetQueue ``

## `` MoviePipelineQueueSubsystem:IsQueueDirty ``

Возвращает значение true, если текущая очередь была изменена с момента её загрузки; в противном случае возвращает false. Обратите внимание, что пустая
очередь, которая используется при первой загрузке MRQ, не считается несохранённой.

`` /Script/MovieRenderPipelineEditor.MoviePipelineQueueSubsystem:IsQueueDirty ``

## `` MoviePipelineQueueSubsystem:IsRendering ``

Возвращает значение "true", если есть активный исполнитель, работающий над созданием видеоролика. Это может относиться к процессу отрисовки кадров
или постобработки (финализации записей в файлах и т. д.). Использовать GetActiveExecutor() и отправить прямой запрос на
получение дополнительных сведений, информации о прогрессе и т. д.

`` /Script/MovieRenderPipelineEditor.MoviePipelineQueueSubsystem:IsRendering ``

## `` MoviePipelineQueueSubsystem:LoadQueue ``

Загружает новую очередь, копируя её в текущую переходную очередь подсистемы очередей (возвращаемую при помощи GetQueue()).

Если bPromptOnReplacingDirtyQueue имеет значение true и текущая очередь была изменена с момента загрузки, появится диалоговое окно
с предложением пользователю удалить внесённые изменения. Если его отклонить (или при загрузке очереди возникнет ошибка), возвращает
false; в противном случае возвращает true. Обратите внимание, что bPromptOnReplacingDirtyQueue фактически игнорируется, если заявка находится в
автоматическом режиме, потому что тогда диалоговое окно принимается автоматически.

`` /Script/MovieRenderPipelineEditor.MoviePipelineQueueSubsystem:LoadQueue ``

## `` MoviePipelineQueueSubsystem:RenderQueueInstanceWithExecutor ``

Аналогичен RenderQueueWithExecutor(), но вместо текущей очереди используется экземпляр заданной очереди.

`` /Script/MovieRenderPipelineEditor.MoviePipelineQueueSubsystem:RenderQueueInstanceWithExecutor ``

## `` MoviePipelineQueueSubsystem:RenderQueueInstanceWithExecutorInstance ``

Аналогичен RenderQueueWithExecutorInstance(), но вместо текущей очереди используется экземпляр заданной очереди.

`` /Script/MovieRenderPipelineEditor.MoviePipelineQueueSubsystem:RenderQueueInstanceWithExecutorInstance ``

## `` MoviePipelineQueueSubsystem:RenderQueueWithExecutor ``

Начинает обработку текущей очереди с предоставленного класса исполнителя. Начинает определяемый реализацией исполнителя асинхронный процесс,
который может запускаться или не запускаться в виде отдельного процесса (или на отдельных машинах).
Исполнитель должен отправлять данные о выполнении заданий в зависимости от реализации самого исполнителя.

@param InExecutorType Подкласс UMoviePipelineExecutorBase. Создаётся и запускается экземпляр класса.
@return Указатель на экземпляр созданного класса. Этот экземпляр будет поддерживаться подсистемой очерёдности в активном состоянии
                         до завершения (или отмены). Реестр отчётов о выполнении и сведений о различных возвратах этого экземпляра.

`` /Script/MovieRenderPipelineEditor.MoviePipelineQueueSubsystem:RenderQueueWithExecutor ``

## `` MoviePipelineQueueSubsystem:RenderQueueWithExecutorInstance ``

Начинает обработку текущей очереди с предоставленного исполнителя. Начинает определяемый реализацией исполнителя асинхронный процесс,
который может запускаться или не запускаться в виде отдельного процесса (или на отдельных машинах).
Исполнитель должен отправлять данные о выполнении заданий в зависимости от реализации самого исполнителя.

@param InExecutor     Экземпляр подкласса UMoviePipelineExecutorBase.

`` /Script/MovieRenderPipelineEditor.MoviePipelineQueueSubsystem:RenderQueueWithExecutorInstance ``

