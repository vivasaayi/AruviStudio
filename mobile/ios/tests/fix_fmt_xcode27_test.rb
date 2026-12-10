require 'minitest/autorun'
require 'tmpdir'
require 'pathname'
require_relative '../fix_fmt_xcode27'

class FixFmtXcode27Test < Minitest::Test
  Status = Struct.new(:success?)
  Spec = Struct.new(:version)
  Pod = Struct.new(:name, :root_spec)
  Sandbox = Struct.new(:root)
  Installer = Struct.new(:pod_targets, :sandbox)
  MARKER = "#if FMT_USE_CONSTEVAL\n#  define FMT_CONSTEVAL consteval"

  def with_header(content = MARKER, version: '11.0.2')
    Dir.mktmpdir do |dir|
      root = Pathname.new(dir)
      header = root + 'fmt/include/fmt/base.h'
      header.dirname.mkpath
      File.write(header, content)
      File.chmod(0444, header)
      installer = Installer.new([Pod.new('fmt', Spec.new(version))], Sandbox.new(root))
      yield installer, header
    end
  end

  def with_xcode(version, success: true, &block)
    Open3.stub(:capture2, ["Xcode #{version}\n", Status.new(success)], &block)
  end

  def test_patches_once_and_preserves_permissions
    with_header do |installer, header|
      with_xcode('27.2') { 2.times { fix_fmt_xcode27(installer) } }
      assert_equal 1, File.read(header).scan('#undef FMT_USE_CONSTEVAL').length
      assert_equal 0444, File.stat(header).mode & 0777
    end
  end

  def test_does_not_change_older_xcode_or_other_fmt_versions
    with_header { |installer, header| with_xcode('26.0') { fix_fmt_xcode27(installer) }; assert_equal MARKER, File.read(header) }
    with_header(version: '12.0.0') { |installer, header| with_xcode('27.2') { fix_fmt_xcode27(installer) }; assert_equal MARKER, File.read(header) }
  end

  def test_fails_closed_for_unrecognized_header_or_xcode
    with_header('changed') { |installer, _| with_xcode('27.2') { assert_raises(RuntimeError) { fix_fmt_xcode27(installer) } } }
    with_header { |installer, _| with_xcode('unknown') { assert_raises(RuntimeError) { fix_fmt_xcode27(installer) } } }
  end
end
