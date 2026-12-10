require 'open3'

# fmt 11.0.2's consteval detection fails with Xcode 27's compiler. Apply the
# workaround only to that generated pod and fail closed if its header changes.
def fix_fmt_xcode27(installer)
  output, status = Open3.capture2('xcodebuild', '-version')
  raise 'Cannot determine Xcode version for fmt compatibility' unless status.success?
  version = output.match(/^Xcode (\d+)\./)
  raise 'Unrecognized Xcode version for fmt compatibility' unless version
  return if version[1].to_i < 27

  target = installer.pod_targets.find { |pod| pod.name == 'fmt' }
  return unless target && target.root_spec.version.to_s == '11.0.2'

  header = installer.sandbox.root + 'fmt/include/fmt/base.h'
  original = File.read(header)
  marker = "#if FMT_USE_CONSTEVAL\n#  define FMT_CONSTEVAL consteval"
  workaround = "#undef FMT_USE_CONSTEVAL\n#define FMT_USE_CONSTEVAL 0\n" + marker
  return if original.include?(workaround)
  raise 'Unexpected fmt header; review Xcode compatibility workaround' unless original.scan(marker).length == 1

  mode = File.stat(header).mode
  begin
    File.chmod(mode | 0200, header)
    File.write(header, original.sub(marker, workaround))
  ensure
    File.chmod(mode, header)
  end
end
