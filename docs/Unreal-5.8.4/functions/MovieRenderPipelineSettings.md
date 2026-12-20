# MovieRenderPipelineSettings

[Все модули](README.md)

## `` MoviePipelineBurnInWidget:OnOutputFrameStarted ``

Вызывается для первого временного и первого пространственного образца для каждого выходного кадра с информацией производимом кадре.
@param        ForPipeline             Конвейер, для которого предназначен вшитый элемент. Он будет оставаться неизменным в течение всего времени действия вшитого виджета.

`` /Script/MovieRenderPipelineSettings.MoviePipelineBurnInWidget:OnOutputFrameStarted ``

## `` MoviePipelineConsoleVariableSetting:AddConsoleVariable ``

Добавляет переопределение консольной переменной с заданным названием и значением и добавит копию, если переменная с указанным
названием уже существует. Возвращает значение true, если операция была успешной, в ином случае — false.
@see См. AddOrUpdateConsoleVariable()

`` /Script/MovieRenderPipelineSettings.MoviePipelineConsoleVariableSetting:AddConsoleVariable ``

## `` MoviePipelineConsoleVariableSetting:AddOrUpdateConsoleVariable ``

Добавляет переопределение консольной переменной с заданным названием и значением, если таковая отсутствует. Если консольная
переменная с заданным названием уже существует, её значение будет обновлено (последняя будет обновляться, если есть
копии с таким же названием). Возвращает значение true, если операция была успешной, в ином случае — false.
@see См. AddConsoleVariable()

`` /Script/MovieRenderPipelineSettings.MoviePipelineConsoleVariableSetting:AddOrUpdateConsoleVariable ``

## `` MoviePipelineConsoleVariableSetting:GetConsoleVariables ``

Получает копию всех переопределений консольных переменных. Они не подлежат изменению; используйте методы модификаторов, если
консольные переменные необходимо обновиться.

`` /Script/MovieRenderPipelineSettings.MoviePipelineConsoleVariableSetting:GetConsoleVariables ``

## `` MoviePipelineConsoleVariableSetting:RemoveConsoleVariable ``

Удаляет переопределение консольной переменной с заданным названием. Если переменных с одним и тем же названием несколько, последнюю
необходимо удалить. Возвращает значение true, если хотя бы одна консольная переменная была удалена, в ином случае — false.
@param bRemoveAllInstances Удалить все переопределения консольных переменных с заданным названием (не только последнее)

`` /Script/MovieRenderPipelineSettings.MoviePipelineConsoleVariableSetting:RemoveConsoleVariable ``

## `` MoviePipelineConsoleVariableSetting:UpdateConsoleVariableEnableState ``

Обновляет состояние включения переопределения консольной переменной с предоставленным названием. При наличии дублирующих консольных переменных
с тем же названием, последняя с предоставленным названием будет обновлена. Возвращает значение true, если операция была
успешной, в ином случае — false.

`` /Script/MovieRenderPipelineSettings.MoviePipelineConsoleVariableSetting:UpdateConsoleVariableEnableState ``

