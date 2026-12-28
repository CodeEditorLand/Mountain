$ErrorActionPreference='Stop'; [Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType=WindowsRuntime] > $null; [Windows.Data.XML.Dom.XmlDocument, Windows.Data.XML.Dom.XmlDocument, ContentType=WindowsRuntime] > $null; $XmlText = @'
__LAND_TOAST_XML__
'@
$XML = New-Object Windows.Data.XML.Dom.XmlDocument; $XML.LoadXml($XmlText); $Toast = [Windows.UI.Notifications.ToastNotification]::new($XML); [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('fiddee.editor.binary').Show($Toast)
