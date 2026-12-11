package dev.horizon.android;

import android.content.ContentProvider;
import android.content.ContentValues;
import android.database.Cursor;
import android.database.MatrixCursor;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.OpenableColumns;

import java.io.File;
import java.io.FileNotFoundException;

/**
 * Hands one downloaded APK to Android's package installer, and nothing else.
 *
 * <p>Android 7 and later refuse a {@code file://} URI to another app, so the installer needs a
 * {@code content://} URI. This provider serves exactly one folder — {@code <files>/client-downloads}
 * — and only files that end in {@code .apk}. It is not exported, so another app cannot pull the
 * files out of it; {@code FLAG_GRANT_READ_URI_PERMISSION} on the install intent is the only way in.
 */
public class ClientDownloadProvider extends ContentProvider {
    public static final String AUTHORITY_SUFFIX = ".clientdownloads";
    private static final String DIR = "client-downloads";

    private File directory() {
        return new File(getContext().getFilesDir(), DIR);
    }

    /** The name part of a URI, refusing anything that could climb out of the folder. */
    private File resolve(Uri uri) throws FileNotFoundException {
        String name = uri.getLastPathSegment();
        if (name == null || name.isEmpty() || !name.endsWith(".apk")
                || name.contains("/") || name.contains("\\") || name.contains("..")) {
            throw new FileNotFoundException("Not a downloaded client build");
        }
        File file = new File(directory(), name);
        try {
            String base = directory().getCanonicalPath() + File.separator;
            if (!file.getCanonicalPath().startsWith(base)) {
                throw new FileNotFoundException("Outside the download folder");
            }
        } catch (java.io.IOException error) {
            throw new FileNotFoundException("Unreadable download folder");
        }
        if (!file.isFile()) {
            throw new FileNotFoundException("That build is not downloaded any more");
        }
        return file;
    }

    @Override
    public boolean onCreate() {
        return true;
    }

    @Override
    public ParcelFileDescriptor openFile(Uri uri, String mode) throws FileNotFoundException {
        if (!"r".equals(mode)) {
            throw new FileNotFoundException("The provider is read-only");
        }
        return ParcelFileDescriptor.open(resolve(uri), ParcelFileDescriptor.MODE_READ_ONLY);
    }

    @Override
    public String getType(Uri uri) {
        return "application/vnd.android.package-archive";
    }

    @Override
    public Cursor query(Uri uri, String[] projection, String selection, String[] selectionArgs,
                        String sortOrder) {
        try {
            File file = resolve(uri);
            String[] columns = projection != null ? projection
                    : new String[] {OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE};
            MatrixCursor cursor = new MatrixCursor(columns, 1);
            Object[] row = new Object[columns.length];
            for (int i = 0; i < columns.length; i++) {
                if (OpenableColumns.DISPLAY_NAME.equals(columns[i])) {
                    row[i] = file.getName();
                } else if (OpenableColumns.SIZE.equals(columns[i])) {
                    row[i] = file.length();
                }
            }
            cursor.addRow(row);
            return cursor;
        } catch (FileNotFoundException missing) {
            return null;
        }
    }

    @Override
    public Uri insert(Uri uri, ContentValues values) {
        return null;
    }

    @Override
    public int delete(Uri uri, String selection, String[] selectionArgs) {
        return 0;
    }

    @Override
    public int update(Uri uri, ContentValues values, String selection, String[] selectionArgs) {
        return 0;
    }
}
