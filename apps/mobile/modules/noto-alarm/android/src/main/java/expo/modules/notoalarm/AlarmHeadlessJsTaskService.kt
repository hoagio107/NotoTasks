package expo.modules.notoalarm

import android.content.Intent
import com.facebook.react.HeadlessJsTaskService
import com.facebook.react.jstasks.HeadlessJsTaskConfig
import com.facebook.react.bridge.Arguments

class AlarmHeadlessJsTaskService : HeadlessJsTaskService() {
    override fun getTaskConfig(intent: Intent?): HeadlessJsTaskConfig? {
        val extras = intent?.extras ?: return null
        
        return HeadlessJsTaskConfig(
            "AlarmHeadlessTask",
            Arguments.fromBundle(extras),
            10000, // timeout of 10s
            true // allowed in foreground
        )
    }
}
